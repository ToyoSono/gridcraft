//! Copied floating objects on the Windows clipboard, in every flavour at
//! once: `image/svg+xml` (vector, what Word/WordCraft paste), `PNG`,
//! `HTML Format` (carrying the objects for another GridCraft instance) and
//! `CF_UNICODETEXT` (the object names). arboard writes one flavour per
//! call, so this goes through clipboard-win's raw format API instead —
//! already in the tree as arboard's Windows backend, BSL-1.0 licensed —
//! which needs no `unsafe` here. winsafe cannot do this: it has no
//! `RegisterClipboardFormat`, and building a `co::CF` from a registered
//! format id is its unsafe `from_raw`.
//!
//! EMF is not written: producing one needs GDI metafile recording, which
//! neither clipboard-win nor winsafe's safe surface offers. SVG is the
//! vector flavour; PNG is the raster fallback.

use clipboard_win::options::NoClear;
use clipboard_win::raw;
use gridcraft_ui_egui::ObjectFlavours;

/// Writes all flavours as one clipboard copy. The order is the order
/// Windows offers them in, so the vector graphic comes first. A flavour
/// that fails is skipped as long as the names text lands; the copy as a
/// whole fails only when the clipboard cannot be opened/emptied or the
/// text cannot be written, and the caller then falls back to HTML+text.
pub fn copy_objects(flavours: &ObjectFlavours) -> Result<(), String> {
    let _clipboard = clipboard_win::Clipboard::new_attempts(10).map_err(|e| e.to_string())?;
    raw::empty().map_err(|e| e.to_string())?;
    if !flavours.svg.is_empty()
        && let Some(format) = clipboard_win::register_format("image/svg+xml")
        && let Err(e) = raw::set_without_clear(format.get(), flavours.svg.as_bytes())
    {
        log::warn!("SVG clipboard flavour unavailable: {e}");
    }
    if !flavours.png.is_empty()
        && let Some(format) = clipboard_win::register_format("PNG")
        && let Err(e) = raw::set_without_clear(format.get(), &flavours.png)
    {
        log::warn!("PNG clipboard flavour unavailable: {e}");
    }
    if !flavours.html.is_empty()
        && let Some(format) = clipboard_win::register_format("HTML Format")
        && let Err(e) = raw::set_html(format.get(), &flavours.html)
    {
        log::warn!("HTML clipboard flavour unavailable: {e}");
    }
    raw::set_string_with(&flavours.text, NoClear).map_err(|e| e.to_string())
}
