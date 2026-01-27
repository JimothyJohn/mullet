pub mod traits;
mod ui;

use eframe::egui;
pub use ui::style;
pub use ui::style::{Colors, Theme};
pub use ui::widgets;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Trait defining the core logic provided by the consuming application.
pub trait MulletState: Default {
    /// Render the main content area.
    fn render_content(&mut self, ui: &mut egui::Ui, theme: &Theme, colors: &Colors);

    /// Render custom menu items inside the hamburger menu.
    /// Returns true if an item was clicked (to close the menu), false otherwise.
    fn render_menu_items(&mut self, _ui: &mut egui::Ui, _theme: &Theme, _colors: &Colors) -> bool {
        false
    }

    // Config hooks
    fn app_title(&self) -> String {
        "Mullet App".to_string()
    }
}

/// The main application wrapper that manages the window, theme, and generic state.
///
/// This struct handles the boilerplate of `eframe`, including:
/// - Background rendering (custom gradient)
/// - Theme toggling (light/dark mode)
/// - Navigation menu (FAB and Sidebar)
/// - Dispatching render calls to the inner `MulletState`.
pub struct MulletApp<S: MulletState> {
    /// The application-specific state (defined by the consumer).
    state: S,
    menu_open: bool,
    dark_mode: bool,
}

impl<S: MulletState> Default for MulletApp<S> {
    fn default() -> Self {
        Self {
            state: S::default(),
            menu_open: false,
            dark_mode: false, // Default to Light
        }
    }
}

impl<S: MulletState> MulletApp<S> {
    /// Draws the subtle diagonal gradient background.
    ///
    /// This uses `egui::Mesh` to interpolate between the background color and the panel color,
    /// creating a soft visual depth that respects the current theme (light/dark).
    fn draw_background(&self, ctx: &egui::Context) {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let screen_rect = ctx.input(|i| i.viewport_rect());

        // Subtle Diagonal Gradient
        let colors = Theme::get(self.dark_mode);

        // Gradient Colors: BG -> Slightly Darker/Lighter Variant
        let color_start = colors.bg;
        let color_end = if self.dark_mode {
            colors.panel // Lighter in dark mode
        } else {
            colors.panel // Darker in light mode (based on palette)
        };

        let rect = screen_rect;
        let mut mesh = egui::Mesh::default();

        // Helper to interpolate Color32
        let lerp_color = |a: egui::Color32, b: egui::Color32, t: f32| -> egui::Color32 {
            let t = t.clamp(0.0, 1.0);
            egui::Color32::from_rgba_premultiplied(
                ((a.r() as f32) * (1.0 - t) + (b.r() as f32) * t) as u8,
                ((a.g() as f32) * (1.0 - t) + (b.g() as f32) * t) as u8,
                ((a.b() as f32) * (1.0 - t) + (b.b() as f32) * t) as u8,
                ((a.a() as f32) * (1.0 - t) + (b.a() as f32) * t) as u8,
            )
        };

        // 4 Vertices for the screen rect
        // Top-Left
        mesh.colored_vertex(rect.min, color_start);
        // Top-Right: Mixed 50/50
        mesh.colored_vertex(
            egui::pos2(rect.right(), rect.top()),
            lerp_color(color_end, color_start, 0.5),
        );
        // Bottom-Right
        mesh.colored_vertex(rect.max, color_end);
        // Bottom-Left: Mixed 50/50
        mesh.colored_vertex(
            egui::pos2(rect.left(), rect.bottom()),
            lerp_color(color_start, color_end, 0.5),
        );

        // 2 Triangles
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);

        painter.add(mesh);
    }
}

impl<S: MulletState + 'static> eframe::App for MulletApp<S> {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Theme::configure(ctx, self.dark_mode);
        let colors = Theme::get(self.dark_mode);

        // Draw background
        self.draw_background(ctx);

        // Top Left "A" Logo (or configurable?)
        // Assuming this is part of the framework identity
        egui::Area::new(egui::Id::new("top_left_logo"))
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let margin = 16.0;
                let rect =
                    egui::Rect::from_min_size(egui::pos2(margin, margin), egui::vec2(50.0, 50.0));

                let response = ui.allocate_rect(rect, egui::Sense::click());

                let color = if response.hovered() {
                    colors.accent // Keep accent on hover
                } else {
                    colors.accent.linear_multiply(0.8) // Slightly dimmer when not hovered
                };

                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "A", // Could be configurable
                    egui::FontId::proportional(24.0),
                    color,
                );

                if response.clicked() {
                    // Navigate to Home? Use state hook?
                    // For now, simple logo.
                }
            });

        // Theme Toggle (Top Right)
        egui::Area::new(egui::Id::new("top_right_toggle"))
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let screen_rect = ctx.input(|i| i.viewport_rect());
                let margin = 16.0;
                let toggle_size = 40.0;

                let toggle_rect = egui::Rect::from_min_size(
                    egui::pos2(
                        screen_rect.right() - margin - toggle_size,
                        screen_rect.top() + margin,
                    ),
                    egui::vec2(toggle_size, toggle_size),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(toggle_rect), |ui| {
                     let icon = if self.dark_mode { "🔆" } else { "🌙" };
                     if widgets::interact_icon_button(
                         ui,
                         icon,
                         egui::vec2(toggle_size, toggle_size),
                         &colors,
                         false
                     ).on_hover_text("Toggle Theme")
                     .clicked()
                     {
                         self.dark_mode = !self.dark_mode;
                     }
                });
            });

        // Floating Action Button (FAB) Menu (Bottom Right)
        let screen_rect = ctx.input(|i| i.viewport_rect());
        let margin = 96.0;
        let fab_size = 64.0; // Twice as big as original 24-30ish


        egui::Area::new(egui::Id::new("bottom_right_fab"))
            .fixed_pos(egui::pos2(
                screen_rect.right() - margin - fab_size,
                screen_rect.bottom() - margin - fab_size,
            ))
            .show(ctx, |ui| {
                // We want the Theme Toggle *above* the Menu FAB
                // So we use a vertical layout, bottom-up if possible, or just place them manually.
                // Since Area is fixed pos, we can just use a vertical UI.

                // Just the Main Menu FAB
                // Theme Toggle moved to top right per user request.

                 if widgets::interact_kebab_button(
                     ui,
                     egui::vec2(fab_size, fab_size),
                     &colors
                 ).clicked() {
                      self.menu_open = !self.menu_open;
                 }
            });

        let screen_rect = ctx.input(|i| i.viewport_rect());
        let margin_x = screen_rect.width() * 0.10;
        let margin_y = screen_rect.height() * 0.10;
        let inner_rect = screen_rect.shrink2(egui::vec2(margin_x, margin_y));

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::TRANSPARENT))
            .show(ctx, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner_rect), |ui| {
                    self.state.render_content(ui, &Theme, &colors);
                });
            });

        // Hamburger Menu Overlay
        if self.menu_open {
            egui::Area::new(egui::Id::new("menu_overlay"))
                .order(egui::Order::Foreground) // Ensure it's on top of FAB/Toggle
                .fixed_pos(egui::pos2(0.0, 0.0))
                .interactable(true)
                .show(ctx, |ui| {
                    let screen_rect = ctx.input(|i| i.viewport_rect());

                    // Backdrop
                    ui.painter().rect_filled(
                        screen_rect,
                        egui::CornerRadius::ZERO,
                        egui::Color32::from_black_alpha(200),
                    );

                    if ui
                        .allocate_rect(screen_rect, egui::Sense::click())
                        .clicked()
                    {
                        self.menu_open = false;
                    }

                    // Menu Panel
                    let menu_width = 250.0;
                    let menu_rect = egui::Rect::from_min_size(
                        egui::pos2(screen_rect.right() - menu_width, screen_rect.top()),
                        egui::vec2(menu_width, screen_rect.height()),
                    );

                    ui.painter().rect_filled(menu_rect, 0.0, colors.panel);

                    // Consume clicks on the menu panel itself so they don't propagate to backdrop
                    ui.allocate_rect(menu_rect, egui::Sense::click());

                    let mut menu_ui = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(menu_rect)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    menu_ui.add_space(20.0);

                    // Call into state to render menu items
                    if self.state.render_menu_items(&mut menu_ui, &Theme, &colors) {
                        self.menu_open = false;
                    }
                });
        }
    }
}

// Helper runners

/// Helper to start the application as a native desktop executable.
///
/// This initializes `eframe` with default native options and launches the app.
#[cfg(not(target_arch = "wasm32"))]
pub fn start_native<S: MulletState + 'static>() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    let _title = S::default().app_title(); // Instantiate just to get title? Or use instance.
    // Ideally user passes title. But we can default.
    // Or we create app first.
    let app = MulletApp::<S>::default();
    eframe::run_native(
        &app.state.app_title(),
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
}

#[cfg(target_arch = "wasm32")]
/// Helper to start the application in a WebAssembly context.
///
/// This attaches to the HTML canvas element with the given `id` and starts the `WebRunner`.
/// It also installs panic hooks and tracing for better debugging in the browser console.
pub async fn start_wasm<S: MulletState + 'static>(
    canvas_id: &str,
) -> Result<(), wasm_bindgen::JsValue> {
    console_error_panic_hook::set_once();
    tracing_wasm::set_as_global_default();

    let document = web_sys::window().unwrap().document().unwrap();
    let canvas = document
        .get_element_by_id(canvas_id)
        .unwrap()
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .unwrap();

    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|_cc| Ok(Box::new(MulletApp::<S>::default()))),
        )
        .await
}
