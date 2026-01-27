use crate::components::generic_form::{FormAction, GenericForm, ItemType};
use app_core::AppState;
use eframe::egui::{self, Ui};
use mullet::style::{Colors, Theme};

/// Common interface for all application pages.
///
/// Each page must implement `show` to render its content using the `egui::Ui`.
pub trait PageImpl {
    fn show(&mut self, ui: &mut Ui, state: &mut AppState, colors: &Colors);
}

// About Page (Was Home) - "advin.io"
/// The static "About" page displaying the branding and tagline.
pub struct About;
impl PageImpl for About {
    fn show(&mut self, ui: &mut Ui, _state: &mut AppState, colors: &Colors) {
        // Main Content (Centered Top)
        ui.vertical_centered(|ui| {
            ui.add_space(50.0);
            ui.label(
                egui::RichText::new(
                    "Yet another high-performance web framework but this time for AI",
                )
                .color(colors.text_secondary)
                .size(18.0),
            );
        });

        // Brand Footer (Bottom)
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            ui.add_space(30.0); // Padding from bottom edge
                                // Lowercase as requested
            ui.label(Theme::h1("advin.io", colors));
        });
    }
}

// Item List Page (Was Project Dashboard)
/// The main dashboard page for managing Projects, Customers, and Products.
///
/// Contains a tabbed interface and a generic form modal for CRUD operations.
pub struct ItemList {
    generic_form: GenericForm,
    show_popup: bool,
    editing_id: Option<usize>,
    active_tab: ItemType,
}

impl Default for ItemList {
    fn default() -> Self {
        Self {
            generic_form: GenericForm::default(),
            show_popup: false,
            editing_id: None,
            active_tab: ItemType::Project,
        }
    }
}

impl PageImpl for ItemList {
    fn show(&mut self, ui: &mut Ui, state: &mut AppState, colors: &Colors) {
        ui.vertical_centered(|ui| {
            ui.add_space(30.0);
            ui.label(Theme::h2("Item List", colors));

            // Tabs
            ui.horizontal(|ui| {
                ui.label("Select Type:");
                if ui
                    .selectable_label(self.active_tab == ItemType::Project, "Projects")
                    .clicked()
                {
                    self.active_tab = ItemType::Project;
                }
                if ui
                    .selectable_label(self.active_tab == ItemType::Customer, "Customers")
                    .clicked()
                {
                    self.active_tab = ItemType::Customer;
                }
                if ui
                    .selectable_label(self.active_tab == ItemType::Product, "Products")
                    .clicked()
                {
                    self.active_tab = ItemType::Product;
                }
            });

            ui.add_space(20.0);

            let btn_text = format!("New {}", self.active_tab);
            if ui
                .button(egui::RichText::new(btn_text).size(16.0))
                .clicked()
            {
                self.show_popup = true;
                self.editing_id = None;
                self.generic_form.reset();
                self.generic_form.set_type(self.active_tab.clone());
            }
        });

        ui.add_space(20.0);

        if self.show_popup {
            let mut open = true;
            let title = if self.editing_id.is_some() {
                "Edit Item"
            } else {
                "New Item"
            };
            let submit_label = if self.editing_id.is_some() {
                "Update"
            } else {
                "Add"
            };

            // 1. Backdrop Area (Full Screen, Low Z-order within Foreground)
            egui::Area::new(egui::Id::new("form_backdrop"))
                .order(egui::Order::Foreground)
                .fixed_pos(egui::pos2(0.0, 0.0))
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let screen_rect = ui.ctx().input(|i| i.viewport_rect());

                    // Draw Dark Background
                    ui.painter().rect_filled(
                        screen_rect,
                        egui::CornerRadius::ZERO,
                        egui::Color32::from_black_alpha(200),
                    );

                    // Handle Dismissal Click
                    // We interact with the whole screen. If the click isn't caught by the window on top, we close.
                    let backdrop_response =
                        ui.interact(screen_rect, ui.id().with("interact"), egui::Sense::click());
                    if backdrop_response.clicked() {
                        open = false;
                    }
                });

            // 2. Content Area (Centered, on top of backdrop)
            // We give it a distinct ID so it floats separately. Order::Foreground means it paints after standard implementation.
            // Since we call this AFTER the backdrop area, it should render on top in the same layer.
            egui::Area::new(egui::Id::new("form_content"))
                .order(egui::Order::Foreground)
                .pivot(egui::Align2::CENTER_CENTER)
                .fixed_pos(ui.ctx().viewport_rect().center())
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    // Frame for the "window" look
                    let frame = egui::Frame::window(&ui.ctx().style())
                        .fill(colors.panel)
                        .inner_margin(24.0)
                        .corner_radius(12.0)
                        .shadow(egui::Shadow::default());

                    let response = frame.show(ui, |ui| {
                        ui.set_min_width(320.0);
                        ui.set_max_width(400.0);

                        // Title
                        ui.heading(
                            egui::RichText::new(title)
                                .strong()
                                .color(colors.text_primary),
                        );
                        ui.add_space(16.0);

                        // Form
                        match self.generic_form.show(ui, submit_label, colors) {
                            FormAction::Cancel => {
                                self.show_popup = false;
                                self.generic_form.reset();
                                self.editing_id = None;
                            }
                            FormAction::AddOrUpdate {
                                item_type,
                                name,
                                description,
                                project_type,
                                expensive,
                                email,
                                active,
                                price,
                                category,
                            } => {
                                match item_type {
                                    ItemType::Project => {
                                        if let Some(id) = self.editing_id {
                                            let _ = state.update_project(
                                                id,
                                                &name,
                                                &description,
                                                project_type,
                                                expensive,
                                            );
                                        } else {
                                            let _ = state.add_project(
                                                &name,
                                                &description,
                                                project_type,
                                                expensive,
                                            );
                                        }
                                    }
                                    ItemType::Customer => {
                                        if let Some(id) = self.editing_id {
                                            let _ =
                                                state.update_customer(id, &name, &email, active);
                                        } else {
                                            let _ = state.add_customer(&name, &email, active);
                                        }
                                    }
                                    ItemType::Product => {
                                        if let Some(id) = self.editing_id {
                                            let _ =
                                                state.update_product(id, &name, price, category);
                                        } else {
                                            let _ = state.add_product(&name, price, category);
                                        }
                                    }
                                }
                                self.show_popup = false;
                                self.generic_form.reset();
                                self.editing_id = None;
                            }
                            FormAction::None => {}
                        }
                    });

                    // IMPORTANT: Consume clicks on the frame so they don't fall through to the backdrop.
                    // This is the "blocker".
                    if response.response.interact(egui::Sense::click()).clicked() {
                        // Swallowed
                    }
                });

            if !open {
                self.show_popup = false;
                self.generic_form.reset();
                self.editing_id = None;
            }
        }

        ui.add_space(20.0);

        // List Items
        egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
            ItemType::Project => {
                let mut to_delete = None;
                for (idx, p) in state.projects.iter().enumerate() {
                    let resp = ui.push_id(idx, |ui| {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&*p.name)
                                            .strong()
                                            .color(colors.text_primary),
                                    );
                                    ui.label(
                                        egui::RichText::new(&*p.description)
                                            .color(colors.text_secondary),
                                    );
                                    ui.label(format!(
                                        "Type: {} | Exp: {}",
                                        p.project_type, p.expensive
                                    ));
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .button(
                                                egui::RichText::new("🗑")
                                                    .color(colors.text_secondary),
                                            )
                                            .on_hover_text("Delete")
                                            .clicked()
                                        {
                                            to_delete = Some(idx);
                                        }
                                    },
                                );
                            });
                        })
                    });

                    if resp.response.interact(egui::Sense::click()).clicked() {
                        self.editing_id = Some(p.id);
                        self.show_popup = true;
                        self.generic_form.set_type(ItemType::Project);
                        self.generic_form.name = p.name.to_string();
                        self.generic_form.description = p.description.to_string();
                        self.generic_form.project_type = p.project_type;
                        self.generic_form.expensive = p.expensive;
                    }
                    ui.add_space(5.0);
                }
                if let Some(idx) = to_delete {
                    state.delete_project(idx);
                }
            }
            ItemType::Customer => {
                let mut to_delete = None;
                for (idx, c) in state.customers.iter().enumerate() {
                    let resp = ui.push_id(idx, |ui| {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&*c.name)
                                            .strong()
                                            .color(colors.text_primary),
                                    );
                                    ui.label(format!("Email: {}", c.email));
                                    ui.label(format!("Active: {}", c.active));
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .button(
                                                egui::RichText::new("🗑")
                                                    .color(colors.text_secondary),
                                            )
                                            .on_hover_text("Delete")
                                            .clicked()
                                        {
                                            to_delete = Some(idx);
                                        }
                                    },
                                );
                            });
                        })
                    });

                    if resp.response.interact(egui::Sense::click()).clicked() {
                        self.editing_id = Some(c.id);
                        self.show_popup = true;
                        self.generic_form.set_type(ItemType::Customer);
                        self.generic_form.name = c.name.to_string();
                        self.generic_form.email = c.email.to_string();
                        self.generic_form.active = c.active;
                    }
                    ui.add_space(5.0);
                }
                if let Some(idx) = to_delete {
                    state.delete_customer(idx);
                }
            }
            ItemType::Product => {
                let mut to_delete = None;
                for (idx, p) in state.products.iter().enumerate() {
                    let resp = ui.push_id(idx, |ui| {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&*p.name)
                                            .strong()
                                            .color(colors.text_primary),
                                    );
                                    ui.label(format!("Price: ${:.2}", p.price));
                                    ui.label(format!("Category: {}", p.category));
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .button(
                                                egui::RichText::new("🗑")
                                                    .color(colors.text_secondary),
                                            )
                                            .on_hover_text("Delete")
                                            .clicked()
                                        {
                                            to_delete = Some(idx);
                                        }
                                    },
                                );
                            });
                        })
                    });

                    if resp.response.interact(egui::Sense::click()).clicked() {
                        self.editing_id = Some(p.id);
                        self.show_popup = true;
                        self.generic_form.set_type(ItemType::Product);
                        self.generic_form.name = p.name.to_string();
                        self.generic_form.price_string = p.price.to_string();
                        self.generic_form.category = p.category;
                    }
                    ui.add_space(5.0);
                }
                if let Some(idx) = to_delete {
                    state.delete_product(idx);
                }
            }
        });
    }
}
