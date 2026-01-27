use eframe::egui::{
    self, Align2, Area, Color32, Context, Frame, Id, Key, Order, RichText, Sense, Ui,
};
use mullet::style::Colors;

pub struct Modal<'a> {
    title: &'a str,
    id: Id,
    open: &'a mut bool,
}

impl<'a> Modal<'a> {
    pub fn new(id: impl std::hash::Hash, title: &'a str, open: &'a mut bool) -> Self {
        Self {
            title,
            id: Id::new(id),
            open,
        }
    }

    pub fn show<R>(
        self,
        ctx: &Context,
        colors: &Colors,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        if !*self.open {
            return None;
        }

        // 1. BACKDROP AREA
        // Use Order::Background to ensure it is strictly behind the content (Foreground).
        let backdrop_id = self.id.with("backdrop");
        let mut close_modal = false;

        Area::new(backdrop_id)
            .order(Order::Background)
            .fixed_pos(egui::pos2(0.0, 0.0))
            .interactable(true)
            .show(ctx, |ui| {
                let screen_rect = ui.ctx().input(|i| i.viewport_rect());

                // Darken screen
                ui.painter().rect_filled(
                    screen_rect,
                    egui::CornerRadius::ZERO,
                    Color32::from_black_alpha(200),
                );

                // Handle clicks on backdrop to dismiss
                // We use a high-priority interaction to catch clicks that miss the window?
                // No, standard interaction is fine because the window area will be ON TOP.
                let response = ui.interact(screen_rect, backdrop_id, Sense::click());
                if response.clicked() {
                    close_modal = true;
                }
            });

        // 2. CONTENT AREA
        // Use Order::Foreground to ensure it renders on top and receives input priority.
        // Pivot::CENTER_CENTER ensures it grows from the center.
        let content_id = self.id.with("content");
        let inner_response = Area::new(content_id)
            .order(Order::Foreground)
            .pivot(Align2::CENTER_CENTER)
            .fixed_pos(ctx.input(|i| i.viewport_rect()).center())
            .interactable(true)
            .show(ctx, |ui| {
                // Frame styling
                let frame = Frame::window(&ctx.style())
                    .fill(colors.panel)
                    .inner_margin(24.0)
                    .corner_radius(12.0)
                    .shadow(egui::Shadow::default());

                frame
                    .show(ui, |ui| {
                        ui.set_min_width(320.0);
                        ui.set_max_width(400.0);

                        // Header
                        ui.horizontal(|ui| {
                            ui.heading(
                                RichText::new(self.title)
                                    .strong()
                                    .color(colors.text_primary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("❌").clicked() {
                                        close_modal = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(16.0);

                        // Contents
                        add_contents(ui)
                    })
                    .inner
            });

        // Handle ECS (Escape to close)
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            *self.open = false;
        }

        if close_modal {
            *self.open = false;
        }

        Some(inner_response.inner)
    }
}
