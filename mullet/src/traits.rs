use crate::ui::style::Theme;
use eframe::egui;

/// A trait that all pages in the application must implement.
/// `S` is the application state type.
pub trait Page<S> {
    /// Draw the page UI.
    fn show(&mut self, ui: &mut egui::Ui, state: &mut S, theme: &Theme);
}
