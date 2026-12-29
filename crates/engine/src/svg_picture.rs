//! SVG pictures pasted or inserted from outside GridCraft: what counts as
//! an SVG document, whether one is safe to keep in a workbook, and the
//! size it is placed at.
//!
//! The bytes are untrusted (a clipboard flavour, a file, another
//! application's copy). They are stored as they arrived — a picture's
//! original bytes, as for PNG — so anything that could run or reach
//! outside the workbook is refused up front: script elements, entity
//! declarations (the billion-laughs vector), and references to anything
//! but fragments and `data:` URLs. The renderer applies the same rule
//! again when it resolves embedded images, so a workbook that arrived
//! with an SVG picture by another route still cannot make it read files.

/// Largest SVG picture accepted, in bytes. The clipboard host caps its
/// read at the same size, so a larger flavour is refused, not truncated.
pub const MAX_SVG_BYTES: usize = 16 * 1024 * 1024;
/// Most elements one SVG picture may hold; a molecule drawing is a few
/// thousand, so this only stops pathological inputs.
const MAX_ELEMENTS: usize = 250_000;

/// The markup after the prolog an SVG document may carry: a byte-order
/// mark, whitespace, an XML declaration, processing instructions,
/// comments and a doctype. `None` when the prolog does not end.
fn after_prolog(text: &str) -> Option<&str> {
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("<?") {
            rest = &after[after.find("?>")? + 2..];
        } else if let Some(after) = rest.strip_prefix("<!--") {
            rest = &after[after.find("-->")? + 3..];
        } else if rest.len() >= 9 && rest[..9].eq_ignore_ascii_case("<!doctype") {
            // A doctype may carry an internal subset in brackets, whose
            // declarations hold `>` of their own.
            let mut depth = 0usize;
            let mut end = None;
            for (i, c) in rest.char_indices() {
                match c {
                    '[' => depth += 1,
                    ']' => depth = depth.saturating_sub(1),
                    '>' if depth == 0 => {
                        end = Some(i + 1);
                        break;
                    }
                    _ => {}
                }
            }
            rest = &rest[end?..];
        } else {
            return Some(rest);
        }
    }
}

/// The root element's tag (`<svg …>`, quotes respected) when `text` is an
/// SVG document: an optional prolog, then an `svg` root, with or without
/// a namespace prefix.
fn root_tag(text: &str) -> Option<&str> {
    let rest = after_prolog(text)?;
    let inner = rest.strip_prefix('<')?;
    let name_end = inner.find(|c: char| c.is_whitespace() || c == '>' || c == '/')?;
    let name = &inner[..name_end];
    let local = name.rsplit(':').next().unwrap_or(name);
    if !local.eq_ignore_ascii_case("svg") || name.is_empty() {
        return None;
    }
    // The tag ends at the first `>` outside quotes.
    let mut quote = None;
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(&rest[..=i]),
            _ => {}
        }
    }
    None
}

/// Whether `text` is an SVG document (see [`root_tag`]). The closing tag
/// is not required: a stored picture is judged by its root and by
/// [`validate_svg`], not by completeness.
pub fn is_svg_document(text: &str) -> bool {
    root_tag(text).is_some()
}

/// Whether `text` is a *complete* SVG document: an `svg` root and its
/// closing tag (or a self-closing root) at the end, past trailing
/// whitespace and comments. Paste uses this for the text flavour, so a
/// cell holding the first lines of SVG markup still pastes as text.
pub fn is_complete_svg_document(text: &str) -> bool {
    let Some(tag) = root_tag(text) else { return false };
    if tag.ends_with("/>") {
        // Self-closing root: complete only when nothing but the prolog
        // and trailing whitespace/comments surround it.
        let Some(rest) = after_prolog(text) else { return false };
        return rest[tag.len()..].trim().is_empty();
    }
    let mut rest = text.trim_end();
    while let Some(head) = rest.strip_suffix("-->") {
        let Some(open) = head.rfind("<!--") else { break };
        rest = head[..open].trim_end();
    }
    // `</svg>` with an optional namespace prefix, as the root had.
    let Some(open) = rest.rfind("</") else { return false };
    let closing = &rest[open + 2..];
    let Some(name) = closing.strip_suffix('>').map(str::trim_end) else { return false };
    name.rsplit(':').next().unwrap_or(name).eq_ignore_ascii_case("svg")
}

/// An attribute of the root tag, by name (the first one wins, as in XML).
fn root_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let bytes = tag.as_bytes();
    let mut i = 0;
    while i < tag.len() {
        // Skip quoted values whole, so a `width=` inside one is not read.
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            while i < tag.len() && bytes[i] != quote {
                i += 1;
            }
            i += 1;
            continue;
        }
        if tag[i..].starts_with(name)
            && (i == 0 || bytes[i - 1].is_ascii_whitespace())
            && let Some(rest) = tag[i + name.len()..].trim_start().strip_prefix('=')
        {
            let rest = rest.trim_start();
            let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'')?;
            let value = &rest[quote.len_utf8()..];
            return value.split(quote).next();
        }
        i += tag[i..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// A length in points: `18.52539mm`, `70`, `1in`, `12pt`… A percentage or
/// a font-relative unit has no absolute size here and gives `None`, as
/// does anything unparseable or not positive. Unitless and `px` are CSS
/// pixels at 96 dpi, so 0.75 pt each — the size Excel places them at.
fn length_pt(value: &str) -> Option<f32> {
    let value = value.trim();
    let split = value.find(|c: char| c.is_ascii_alphabetic() || c == '%').unwrap_or(value.len());
    let (number, unit) = value.split_at(split);
    let number: f32 = number.trim().parse().ok()?;
    if !number.is_finite() || number <= 0.0 {
        return None;
    }
    let factor = match unit.trim().to_ascii_lowercase().as_str() {
        "" | "px" => 0.75,
        "pt" => 1.0,
        "pc" => 12.0,
        "in" => 72.0,
        "cm" => 72.0 / 2.54,
        "mm" => 72.0 / 25.4,
        _ => return None,
    };
    let pt = number * factor;
    (pt.is_finite() && pt > 0.0 && pt <= 1_000_000.0).then_some(pt)
}

/// The `viewBox` width and height, in user units.
fn view_box(tag: &str) -> Option<(f32, f32)> {
    let parts: Vec<f32> =
        root_attr(tag, "viewBox")?.split(|c: char| c.is_whitespace() || c == ',').filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [_, _, w, h] if *w > 0.0 && *h > 0.0 && w.is_finite() && h.is_finite() => Some((*w, *h)),
        _ => None,
    }
}

/// The size an SVG picture is placed at, in points: its `width`/`height`
/// when they are absolute lengths (a molecule at its true physical size,
/// as Excel places it), the missing side from the `viewBox` aspect, and
/// the `viewBox` itself (user units as CSS pixels) when neither side is
/// absolute. No size anywhere places at the raster fallback, 320 × 240.
fn natural_size_pt(tag: &str) -> (f32, f32) {
    let width = root_attr(tag, "width").and_then(length_pt);
    let height = root_attr(tag, "height").and_then(length_pt);
    let view = view_box(tag);
    match (width, height, view) {
        (Some(w), Some(h), _) => (w, h),
        (Some(w), None, Some((vw, vh))) => (w, w * vh / vw),
        (None, Some(h), Some((vw, vh))) => (h * vw / vh, h),
        (Some(w), None, None) => (w, w * 0.75),
        (None, Some(h), None) => (h / 0.75, h),
        (None, None, Some((vw, vh))) => (vw * 0.75, vh * 0.75),
        (None, None, None) => (320.0, 240.0),
    }
}

/// Whether a reference stays inside the document: a fragment (`#id`) or
/// an embedded `data:` URL. Anything else — `http:`, `file:`, a relative
/// path, `javascript:` — reaches outside and is refused.
fn reference_is_internal(value: &str) -> bool {
    let value = value.trim();
    value.starts_with('#') || value.get(..5).is_some_and(|head| head.eq_ignore_ascii_case("data:"))
}

/// Checks untrusted SVG bytes and returns the placed size in points.
/// The scan is textual, not a parse: it refuses the constructs that make
/// a stored picture dangerous or non-self-contained wherever they appear,
/// and leaves well-formedness to the renderer (a malformed picture draws
/// as a placeholder, as a malformed PNG does). A `<script` inside a
/// comment or a label is refused too; that is the safe side to err on.
pub fn validate_svg(data: &[u8]) -> Result<(f32, f32), String> {
    if data.len() > MAX_SVG_BYTES {
        return Err(format!("the SVG picture is larger than {} MiB", MAX_SVG_BYTES / (1024 * 1024)));
    }
    let text = std::str::from_utf8(data).map_err(|_| "the SVG picture is not UTF-8 text".to_string())?;
    let tag = root_tag(text).ok_or("the picture is not an SVG document")?;
    let lower = text.to_ascii_lowercase();
    if lower.contains("<!entity") {
        return Err("the SVG picture declares entities and can't be pasted".into());
    }
    if lower.contains("<script") {
        return Err("the SVG picture contains a script and can't be pasted".into());
    }
    if lower.matches('<').count() > MAX_ELEMENTS {
        return Err("the SVG picture has too many elements to paste".into());
    }
    // Every href / xlink:href must stay inside the document.
    for (at, _) in lower.match_indices("href") {
        let rest = lower[at + 4..].trim_start();
        let Some(rest) = rest.strip_prefix('=').map(str::trim_start) else { continue };
        let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
        let Some(value) = rest[quote.len_utf8()..].split(quote).next() else { continue };
        if !reference_is_internal(value) {
            return Err("the SVG picture references something outside itself and can't be pasted".into());
        }
    }
    // A stylesheet reference likewise: url(…) to anything but a fragment
    // or an embedded data: URL.
    for (at, _) in lower.match_indices("url(") {
        let rest = lower[at + 4..].trim_start().trim_start_matches(['"', '\'']);
        if !reference_is_internal(rest) {
            return Err("the SVG picture references something outside itself and can't be pasted".into());
        }
    }
    Ok(natural_size_pt(tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_are_told_from_markup_fragments() {
        assert!(is_svg_document("<svg xmlns=\"http://www.w3.org/2000/svg\"/>"));
        assert!(is_svg_document("\u{feff}<?xml version=\"1.0\"?><!-- c --><svg:svg/>"));
        assert!(is_svg_document("<!DOCTYPE svg [ <!ENTITY x \"y\"> ]><svg/>"));
        assert!(!is_svg_document("<svgx/>"));
        assert!(!is_svg_document("see <svg/> here"));
        assert!(!is_svg_document("<html><svg/></html>"));
        assert!(is_complete_svg_document("<?xml version=\"1.0\"?><svg><rect/></svg>\n"));
        assert!(is_complete_svg_document("<svg/>"));
        assert!(!is_complete_svg_document("<svg><rect/>"));
        assert!(!is_complete_svg_document("<svg/> trailing"));
    }

    #[test]
    fn sizes_come_from_lengths_then_the_view_box() {
        // BKChem's molecule: millimetres at their true physical size.
        let (w, h) = validate_svg(br#"<svg width="18.52539mm" height="20.64258mm" viewBox="0 0 70 78"/>"#).unwrap();
        assert!((w - 52.5).abs() < 0.1 && (h - 58.5).abs() < 0.1, "{w} x {h}");
        // One absolute side: the other keeps the viewBox aspect.
        let (w, h) = validate_svg(br#"<svg width="2in" viewBox="0 0 70 78"/>"#).unwrap();
        assert!((w - 144.0).abs() < 0.1 && (h - 144.0 * 78.0 / 70.0).abs() < 0.1, "{w} x {h}");
        // Percentages are not absolute: the viewBox, as CSS pixels.
        assert_eq!(validate_svg(br#"<svg width="100%" height="100%" viewBox="0 0 70 78"/>"#).unwrap(), (52.5, 58.5));
        assert_eq!(validate_svg(b"<svg/>").unwrap(), (320.0, 240.0));
    }

    #[test]
    fn dangerous_or_external_svg_is_refused() {
        for bad in [
            &b"<svg><script>alert(1)</script></svg>"[..],
            b"<!DOCTYPE svg [<!ENTITY x \"y\">]><svg/>",
            br#"<svg><image href="https://example.com/x.png"/></svg>"#,
            br#"<svg><image xlink:href="file:///etc/passwd"/></svg>"#,
            br#"<svg><image href="sibling.png"/></svg>"#,
            br#"<svg><style>@import url(http://example.com/x.css);</style></svg>"#,
            b"<html/>",
            b"\xff\xfe<\x00",
        ] {
            assert!(validate_svg(bad).is_err(), "{}", String::from_utf8_lossy(bad));
        }
        // Fragments and embedded data stay.
        assert!(validate_svg(br##"<svg><use href="#a"/><image href="data:image/png;base64,iVBORw0KGgo="/></svg>"##).is_ok());
        assert!(validate_svg(&vec![b'x'; MAX_SVG_BYTES + 1]).is_err());
    }
}
