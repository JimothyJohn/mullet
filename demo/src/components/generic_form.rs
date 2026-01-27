use app_core::{CategoryEnum, ProjectType};
use egui::Ui;

#[derive(Clone, PartialEq, Debug)]
pub enum ItemType {
    Project,
    Customer,
    Product,
}

impl Default for ItemType {
    fn default() -> Self {
        Self::Project
    }
}

// Helper to stringify ItemType for display
impl std::fmt::Display for ItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ItemType::Project => write!(f, "Project"),
            ItemType::Customer => write!(f, "Customer"),
            ItemType::Product => write!(f, "Product"),
        }
    }
}

pub enum FormAction {
    None,
    Cancel,
    AddOrUpdate {
        // Shared
        item_type: ItemType,
        name: String,

        // Project specific
        description: String,
        project_type: ProjectType,
        expensive: bool,

        // Customer specific
        email: String,
        active: bool,

        // Product specific
        price: f32, // Stored as string in form for editing? Or direct f32
        category: CategoryEnum,
    },
}

pub struct GenericForm {
    pub item_type: ItemType,

    // Fields
    pub name: String,

    // Project
    pub description: String,
    pub project_type: ProjectType,
    pub expensive: bool,

    // Customer
    pub email: String,
    pub active: bool,

    // Product
    // We use a string for price editing to avoid parsing issues during typing
    pub price_string: String,
    pub category: CategoryEnum,
}

impl Default for GenericForm {
    fn default() -> Self {
        Self {
            item_type: ItemType::Project,
            name: String::new(),

            description: String::new(),
            project_type: ProjectType::One,
            expensive: false,

            email: String::new(),
            active: true,

            price_string: "0.00".to_string(),
            category: CategoryEnum::Electronics,
        }
    }
}

impl GenericForm {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn set_type(&mut self, t: ItemType) {
        self.item_type = t;
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        submit_label: &str,
        colors: &mullet::style::Colors,
    ) -> FormAction {
        let mut action = FormAction::None;

        ui.vertical(|ui| {
            ui.add_space(10.0);

            // Shared Name
            ui.horizontal(|ui| {
                ui.label(mullet::style::Theme::param_label("Name:", colors));
                ui.text_edit_singleline(&mut self.name);
            });
            ui.add_space(10.0);

            match self.item_type {
                ItemType::Project => {
                    // Description
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Desc:", colors));
                        ui.text_edit_singleline(&mut self.description);
                    });
                    ui.add_space(10.0);

                    // Type Dropdown
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Type:", colors));
                        egui::ComboBox::from_id_salt("project_type")
                            .selected_text(format!("{}", self.project_type))
                            .show_ui(ui, |ui| {
                                for t in ProjectType::all() {
                                    ui.selectable_value(
                                        &mut self.project_type,
                                        t,
                                        format!("{}", t),
                                    );
                                }
                            });
                    });
                    ui.add_space(10.0);

                    // Expensive Checkbox
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Expensive:", colors));
                        ui.checkbox(&mut self.expensive, "");
                    });
                }
                ItemType::Customer => {
                    // Email
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Email:", colors));
                        ui.text_edit_singleline(&mut self.email);
                    });
                    ui.add_space(10.0);

                    // Active Checkbox
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Active:", colors));
                        ui.checkbox(&mut self.active, "");
                    });
                }
                ItemType::Product => {
                    // Price
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Price:", colors));
                        ui.text_edit_singleline(&mut self.price_string);
                    });
                    ui.add_space(10.0);

                    // Category Dropdown
                    ui.horizontal(|ui| {
                        ui.label(mullet::style::Theme::param_label("Cat:", colors));
                        egui::ComboBox::from_id_salt("product_category")
                            .selected_text(format!("{}", self.category))
                            .show_ui(ui, |ui| {
                                for c in CategoryEnum::all() {
                                    ui.selectable_value(&mut self.category, c, format!("{}", c));
                                }
                            });
                    });
                }
            }

            ui.add_space(20.0);

            // Buttons
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    action = FormAction::Cancel;
                }
                if ui.button(submit_label).clicked() {
                    if !self.name.is_empty() {
                        action = FormAction::AddOrUpdate {
                            item_type: self.item_type.clone(),
                            name: self.name.clone(),

                            description: self.description.clone(),
                            project_type: self.project_type,
                            expensive: self.expensive,

                            email: self.email.clone(),
                            active: self.active,

                            price: self.price_string.parse().unwrap_or(0.0),
                            category: self.category,
                        };
                    }
                }
            });
        });

        action
    }
}
