use app_core::AppState as CoreState;
use eframe::egui;
use mullet::{Colors, MulletState, Theme};

use crate::pages::{About, ItemList, PageImpl};

#[derive(PartialEq)]
/// High-level navigation states for the application.
enum PageEnum {
    Home, // Pulse Animation
    About,
    Dashboard,
    Contact,
}

/// The concrete implementation of the Demo Application.
///
/// Holds the application state, current navigation page, and instances of page controllers.
pub struct DemoApp {
    core: CoreState,
    current_page: PageEnum,
    page_about: About,
    page_item_list: ItemList,
}

impl Default for DemoApp {
    fn default() -> Self {
        Self {
            core: CoreState::new(),
            current_page: PageEnum::Home,
            page_about: About,
            page_item_list: ItemList::default(),
        }
    }
}

impl MulletState for DemoApp {
    fn app_title(&self) -> String {
        "Demo App".to_string()
    }

    fn render_content(&mut self, ui: &mut egui::Ui, _theme: &Theme, colors: &Colors) {
        match self.current_page {
            PageEnum::Home => {
                // Pulse Animation logic (Simplified manually or copied from original)
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        let available_height = ui.available_height();
                        ui.add_space(available_height * 0.3);

                        let t = ui.input(|i| i.time);
                        let shimmer = (t * 2.5).sin() * 0.15 + 0.85;
                        let color = colors.text_primary.linear_multiply(shimmer as f32);

                        ui.label(
                            egui::RichText::new("mullet")
                                .size(80.0)
                                .color(color)
                                .family(egui::FontFamily::Proportional),
                        );

                        ui.label(
                            egui::RichText::new(
                                "Business logic in the frontend, party in the backend.",
                            )
                            .size(18.0)
                            .color(colors.text_secondary)
                            .italics(),
                        );

                        ui.ctx().request_repaint();
                    });
                });
            }
            PageEnum::About => self.page_about.show(ui, &mut self.core, colors),
            PageEnum::Dashboard => self.page_item_list.show(ui, &mut self.core, colors),
            PageEnum::Contact => {
                ui.vertical_centered(|ui| {
                    ui.add_space(50.0);
                    // Use Theme static helper through Theme type reference?
                    // Theme::h1 is static.
                    ui.label(Theme::h1("Contact Us", colors));
                    ui.add_space(20.0);
                    ui.hyperlink_to(
                        egui::RichText::new("nick@advin.io")
                            .size(20.0)
                            .color(colors.accent),
                        "mailto:nick@advin.io",
                    );
                });
            }
        }
    }

    fn render_menu_items(&mut self, ui: &mut egui::Ui, _theme: &Theme, colors: &Colors) -> bool {
        let mut closed = false;

        use mullet::widgets;

        let mut nav_btn = |text: &str, page: PageEnum| {
            ui.vertical_centered(|ui| {
                if widgets::interact_button(ui, egui::RichText::new(text).size(20.0), colors)
                    .clicked()
                {
                    self.current_page = page;
                    closed = true;
                }
            });
            ui.add_space(10.0);
        };

        nav_btn("home", PageEnum::Home);
        nav_btn("about", PageEnum::About);
        nav_btn("dashboard", PageEnum::Dashboard);
        nav_btn("contact", PageEnum::Contact);

        closed
    }
}
