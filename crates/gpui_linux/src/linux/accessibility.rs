//! The window's link to screen readers, or nothing when the `accessibility` feature is off.

#[cfg(feature = "accessibility")]
pub(crate) use accesskit_unix::Adapter;

#[cfg(not(feature = "accessibility"))]
pub(crate) struct Adapter;

#[cfg(not(feature = "accessibility"))]
impl Adapter {
    pub(crate) fn new(
        _: impl accesskit::ActivationHandler,
        _: impl accesskit::ActionHandler,
        _: impl accesskit::DeactivationHandler,
    ) -> Self {
        Self
    }

    pub(crate) fn update_if_active(&mut self, _: impl FnOnce() -> accesskit::TreeUpdate) {}

    pub(crate) fn update_window_focus_state(&mut self, _: bool) {}

    #[cfg(feature = "x11")]
    pub(crate) fn set_root_window_bounds(&mut self, _: accesskit::Rect, _: accesskit::Rect) {}
}
