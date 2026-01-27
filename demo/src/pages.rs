use crate::app::{AppMsg, API_URL};
use crate::components::generic_form::{FormAction, GenericForm, ItemType};
use app_core::{AppState, Customer, Product, Project};
use eframe::egui::{self, Ui};
use mullet::style::{Colors, Theme};
use std::sync::mpsc::Sender;

/// Common interface for all application pages.
///
/// Each page must implement `show` to render its content using the `egui::Ui`.
pub trait PageImpl {
    fn show(&mut self, ui: &mut Ui, state: &mut AppState, colors: &Colors, tx: &Sender<AppMsg>);
}

// About Page (Was Home) - "advin.io"
/// The static "About" page displaying the branding and tagline.
pub struct About;
impl PageImpl for About {
    fn show(&mut self, ui: &mut Ui, _state: &mut AppState, colors: &Colors, _tx: &Sender<AppMsg>) {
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
    fn show(&mut self, ui: &mut Ui, state: &mut AppState, colors: &Colors, tx: &Sender<AppMsg>) {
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

        // Modal
        use crate::components::modal::Modal;

        // Prepare Title and Labels (Immutable borrow of editing_id)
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

        // SPLIT BORROWS:
        // extracting mutable references to fields so closure can capture them
        // disjointly from self.show_popup (which is passed to Modal).
        let generic_form = &mut self.generic_form;
        let editing_id = &mut self.editing_id;

        // Modal Logic
        // Returns `Some(true)` if we should close via Cancel/Submit.
        // Modal itself handles Backdrop/ESC closure via &mut self.show_popup.
        let should_close = Modal::new(egui::Id::new("item_modal"), title, &mut self.show_popup)
            .show(ui.ctx(), colors, |ui| {
                match generic_form.show(ui, submit_label, colors) {
                    FormAction::Cancel => {
                        return true; // Signal to close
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
                                let p = Project {
                                    id: if let Some(id) = *editing_id {
                                        id
                                    } else {
                                        state.next_id
                                    },
                                    name: name.as_str().try_into().unwrap(),
                                    description: description.as_str().try_into().unwrap(),
                                    project_type,
                                    expensive,
                                };
                                let method = if editing_id.is_some() { "PUT" } else { "POST" };

                                let body = serde_json::to_vec(&p).unwrap();
                                let headers =
                                    ehttp::Headers::new(&[("Content-Type", "application/json")]);
                                #[cfg(target_arch = "wasm32")]
                                let request = ehttp::Request {
                                    method: method.to_string(),
                                    url: format!("{}/project", API_URL),
                                    body,
                                    headers,
                                    mode: ehttp::Mode::Cors,
                                };
                                #[cfg(not(target_arch = "wasm32"))]
                                let request = ehttp::Request {
                                    method: method.to_string(),
                                    url: format!("{}/project", API_URL),
                                    body,
                                    headers,
                                };

                                let tx = tx.clone();
                                ehttp::fetch(request, move |response| {
                                    if let Ok(resp) = response {
                                        if resp.status == 200 {
                                            let _ = tx.send(AppMsg::Reload);
                                        }
                                    }
                                });
                            }
                            ItemType::Customer => {
                                let c = Customer {
                                    id: if let Some(id) = *editing_id {
                                        id
                                    } else {
                                        state.next_id
                                    },
                                    name: name.as_str().try_into().unwrap(),
                                    email: email.as_str().try_into().unwrap(),
                                    active,
                                };
                                let method = if editing_id.is_some() { "PUT" } else { "POST" };

                                let body = serde_json::to_vec(&c).unwrap();
                                let headers =
                                    ehttp::Headers::new(&[("Content-Type", "application/json")]);
                                #[cfg(target_arch = "wasm32")]
                                let request = ehttp::Request {
                                    method: method.to_string(),
                                    url: format!("{}/customer", API_URL),
                                    body,
                                    headers,
                                    mode: ehttp::Mode::Cors,
                                };
                                #[cfg(not(target_arch = "wasm32"))]
                                let request = ehttp::Request {
                                    method: method.to_string(),
                                    url: format!("{}/customer", API_URL),
                                    body,
                                    headers,
                                };

                                let tx = tx.clone();
                                ehttp::fetch(request, move |response| {
                                    if let Ok(resp) = response {
                                        if resp.status == 200 {
                                            let _ = tx.send(AppMsg::Reload);
                                        }
                                    }
                                });
                            }
                            ItemType::Product => {
                                let p = Product {
                                    id: if let Some(id) = *editing_id {
                                        id
                                    } else {
                                        state.next_id
                                    },
                                    name: name.as_str().try_into().unwrap(),
                                    price,
                                    category,
                                };
                                let method = if editing_id.is_some() { "PUT" } else { "POST" };

                                let body = serde_json::to_vec(&p).unwrap();
                                let headers =
                                    ehttp::Headers::new(&[("Content-Type", "application/json")]);
                                #[cfg(target_arch = "wasm32")]
                                let request = ehttp::Request {
                                    method: method.to_string(),
                                    url: format!("{}/product", API_URL),
                                    body,
                                    headers,
                                    mode: ehttp::Mode::Cors,
                                };
                                #[cfg(not(target_arch = "wasm32"))]
                                let request = ehttp::Request {
                                    method: method.to_string(),
                                    url: format!("{}/product", API_URL),
                                    body,
                                    headers,
                                };

                                let tx = tx.clone();
                                ehttp::fetch(request, move |response| {
                                    if let Ok(resp) = response {
                                        if resp.status == 200 {
                                            let _ = tx.send(AppMsg::Reload);
                                        }
                                    }
                                });
                            }
                        }
                        return true; // Signal to close
                    }
                    FormAction::None => {
                        return false;
                    }
                }
            });

        // Handle External Close (captured by Modal) OR Internal Close (returned true)
        if let Some(true) = should_close {
            self.show_popup = false;
        }

        // Cleanup if closed
        if !self.show_popup {
            self.generic_form.reset();
            self.editing_id = None;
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
                    let p = &state.projects[idx];
                    let tx = tx.clone();
                    // We need a unique ID struct.
                    // Construct JSON manually for simplicity to avoid overhead of creating a dedicated newtype struct just for the ID.
                    // e.g., {"id": 123}
                    let body = format!("{{\"id\": {}}}", p.id).into_bytes();

                    let headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);

                    // Platform-specific Request Configuration:
                    // - WASM: Requires `mode: Cors` to handle Cross-Origin Resource Sharing.
                    // - Native: Standard request.
                    #[cfg(target_arch = "wasm32")]
                    let request = ehttp::Request {
                        method: "DELETE".to_string(),
                        url: format!("{}/project", API_URL),
                        body,
                        headers,
                        mode: ehttp::Mode::Cors,
                    };
                    #[cfg(not(target_arch = "wasm32"))]
                    let request = ehttp::Request {
                        method: "DELETE".to_string(),
                        url: format!("{}/project", API_URL),
                        body,
                        headers,
                    };

                    ehttp::fetch(request, move |response| {
                        if let Ok(resp) = response {
                            if resp.status == 200 {
                                let _ = tx.send(AppMsg::Reload);
                            } else {
                                let _ = tx
                                    .send(AppMsg::Error(format!("Delete Failed: {}", resp.status)));
                            }
                        }
                    });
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
                    let c = &state.customers[idx];
                    let tx = tx.clone();
                    let body = format!("{{\"id\": {}}}", c.id).into_bytes();
                    let headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);

                    #[cfg(target_arch = "wasm32")]
                    let request = ehttp::Request {
                        method: "DELETE".to_string(),
                        url: format!("{}/customer", API_URL),
                        body,
                        headers,
                        mode: ehttp::Mode::Cors,
                    };
                    #[cfg(not(target_arch = "wasm32"))]
                    let request = ehttp::Request {
                        method: "DELETE".to_string(),
                        url: format!("{}/customer", API_URL),
                        body,
                        headers,
                    };

                    ehttp::fetch(request, move |response| {
                        if let Ok(resp) = response {
                            if resp.status == 200 {
                                let _ = tx.send(AppMsg::Reload);
                            } else {
                                let _ = tx
                                    .send(AppMsg::Error(format!("Delete Failed: {}", resp.status)));
                            }
                        }
                    });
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
                    let p = &state.products[idx];
                    let tx = tx.clone();
                    let body = format!("{{\"id\": {}}}", p.id).into_bytes();
                    let headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);

                    #[cfg(target_arch = "wasm32")]
                    let request = ehttp::Request {
                        method: "DELETE".to_string(),
                        url: format!("{}/product", API_URL),
                        body,
                        headers,
                        mode: ehttp::Mode::Cors,
                    };
                    #[cfg(not(target_arch = "wasm32"))]
                    let request = ehttp::Request {
                        method: "DELETE".to_string(),
                        url: format!("{}/product", API_URL),
                        body,
                        headers,
                    };

                    ehttp::fetch(request, move |response| {
                        if let Ok(resp) = response {
                            if resp.status == 200 {
                                let _ = tx.send(AppMsg::Reload);
                            } else {
                                let _ = tx
                                    .send(AppMsg::Error(format!("Delete Failed: {}", resp.status)));
                            }
                        }
                    });
                }
            }
        });
    }
}
