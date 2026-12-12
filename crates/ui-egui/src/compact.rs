//! Phone-width windows (issue #12).
//!
//! The desktop layout puts the notebooks, the ribbon and the page side by side, which needs a
//! window several hundred points wide. On a phone held upright, or any window narrower than
//! [`COMPACT_BELOW`], the window instead shows one thing at a time, as phone note apps do:
//!
//! - the notebooks list fills the window until a page is opened;
//! - an opened page then fills the window, and the page's Full page button, or Android's Back
//!   button, brings the list back;
//! - the tool drawer opens any ribbon tab without changing the saved desktop layout;
//! - on a touch screen a finger drag scrolls the panes, and two fingers scroll the page (one
//!   finger still writes, selects and moves boxes on it).
//!
//! The same rules apply on every platform, so a narrow desktop window or the browser build
//! on a phone get the same layout as the Android app.

/// The width, in points, below which the window uses the one-thing-at-a-time layout. Narrow
/// tablets in portrait (600 points and up) keep the desktop layout.
pub const COMPACT_BELOW: f32 = 600.0;

/// Whether a window this many points wide uses the compact layout.
pub fn is_compact(width: f32) -> bool {
    width < COMPACT_BELOW
}

/// A short landscape phone should keep its navigation when rotated. A short
/// desktop window still has a mouse and enough horizontal space for two panes.
pub fn phone_layout(width: f32, height: f32, touch: bool) -> bool {
    is_compact(width) || (touch && width < 1000.0 && height < 500.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_landscape_uses_the_short_edge_only_for_touch_devices() {
        assert!(phone_layout(844.0, 390.0, true));
        assert!(phone_layout(360.0, 780.0, false));
        assert!(!phone_layout(844.0, 390.0, false));
        assert!(!phone_layout(1024.0, 768.0, true));
    }

    #[test]
    fn phones_are_compact_and_tablets_are_not() {
        // A typical phone in portrait, a small phone, and a phone in landscape.
        assert!(is_compact(360.0));
        assert!(is_compact(412.0));
        assert!(is_compact(599.0));
        // A small tablet in portrait and the desktop window's smallest width.
        assert!(!is_compact(600.0));
        assert!(!is_compact(820.0));
    }
}
