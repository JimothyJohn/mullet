use egui::{Color32, Response, Ui, Vec2, WidgetText};
use super::style::Colors;

/// A button with "Earthy" interaction feedback (scale + glow/blur).
///
/// This widget implements a custom interaction model where the button scales down
/// when clicked and emits a soft "glow" (simulated blur) when hovered.
pub fn interact_button(ui: &mut Ui, text: impl Into<WidgetText>, colors: &Colors) -> Response {
    let text: WidgetText = text.into();
    // Calculate size based on text? Or use standard padding.
    // Let's rely on standard button layout but draw custom background.
    
    // Allocate space
    let galley = text.into_galley(ui, None, f32::INFINITY, egui::TextStyle::Button);
    let padding = Vec2::new(20.0, 12.0); // Generous padding
    let desired_size = galley.size() + padding * 2.0;

    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

    // Animation: Scale
    // We need to use `animate_bool` for hover/click state if we want smooth transitions.
    // Or just rely on `ctx.animate_value_with_time`.
    
    let is_hovered = response.hovered();
    let is_clicked = response.is_pointer_button_down_on();
    
    // Scale factor: 1.0 normally, 0.95 when clicked.
    // We can use a simple lerp based on state.
    let _target_scale = if is_clicked { 0.95 } else if is_hovered { 1.05 } else { 1.0 };
    // Smooth scale? excessive for now, direct is responsive.
    // Actually, responsive feels better for click.
    
    // Hover "Glow" / "Blur" simulation
    // Draw a shadow/glow rect behind that is larger and transparent
    if is_hovered {
        let glow_size = 8.0;
        let glow_rect = rect.expand(glow_size);
        ui.painter().rect_filled(
            glow_rect,
            egui::CornerRadius::same(8),
            colors.accent.linear_multiply(0.2), // Soft glow
        );
    }
    
    // Draw Background
    let _bg_color = if is_hovered { colors.panel } else { colors.bg };
    // If we want "Earthy" feel, maybe panel color for button normally?
    // Let's stick to simple logic: 
    // Normal: Panel
    // Hover: Panel + Tint
    
    let bg_color = if is_hovered {
        colors.panel.linear_multiply(0.8) // Darker/Richer
    } else {
        colors.panel
    };

    // Apply scale transform to rect for visual feedback?
    // Egui verifies clicks on original rect. Visuals can be offset.
    let visual_rect = if is_clicked {
        rect.shrink(2.0) // Poor man's scale
    } else {
        rect
    };

    ui.painter().rect_filled(
        visual_rect,
        egui::CornerRadius::same(6),
        bg_color,
    );
    
    // Text
    let text_pos = visual_rect.center() - galley.size() / 2.0;
    ui.painter().galley(text_pos, galley, colors.text_primary);

    response
}

/// A simplified icon button version for FAB (Floating Action Button) or Toggle use.
///
/// Wraps `interact_button` logic but optimized for square/circular icon layouts.
/// Supports a "filled" mode (solid background) or standard transparent/ghost mode.
pub fn interact_icon_button(
    ui: &mut Ui, 
    icon: &str, 
    size: Vec2, 
    colors: &Colors, 
    filled: bool
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    let is_hovered = response.hovered();
    let is_clicked = response.is_pointer_button_down_on();

    // Hover Glow
    if is_hovered {
        let glow_rect = rect.expand(6.0);
        ui.painter().rect_filled(
            glow_rect,
            egui::CornerRadius::same((size.x / 2.0) as u8),
            colors.accent.linear_multiply(0.2),
        );
    }

    let visual_rect = if is_clicked {
        rect.shrink(2.0)
    } else {
        rect
    };

    let bg_color = if filled {
        if is_hovered { colors.accent } else { colors.bg }
    } else {
         if is_hovered { colors.panel.linear_multiply(0.5) } else { Color32::TRANSPARENT }
    };

    let text_color = if filled && is_hovered {
        colors.bg
    } else {
        colors.text_primary
    };
    
    if filled || is_hovered {
         ui.painter().rect_filled(
            visual_rect,
            egui::CornerRadius::same((size.x / 2.0) as u8),
            bg_color,
        );
    }
    
    if filled {
         ui.painter().rect_stroke(
            visual_rect,
             egui::CornerRadius::same((size.x / 2.0) as u8),
             egui::Stroke::new(1.0, colors.panel),
             egui::StrokeKind::Middle
        );
    }

    ui.painter().text(
        visual_rect.center(),
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(size.y * 0.6), // Scale icon to button
        text_color,
    );

    response
}

/// A specific button for the Kebab menu (three vertical dots).
///
/// Features:
/// - Manually drawn dots (circles) to avoid font dependency.
/// - "Living" animation: dots oscillate in size ("breathing effect") to invite interaction.
/// - Transparent background by default.
pub fn interact_kebab_button(
    ui: &mut Ui,
    size: Vec2,
    colors: &Colors,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    let is_hovered = response.hovered();
    let is_clicked = response.is_pointer_button_down_on();

    // Visual rect for click feedback (shrink)
    let visual_rect = if is_clicked {
        rect.shrink(2.0)
    } else {
        rect
    };
    
    // Radius for circle (half of width/height)
    let radius = size.x.min(size.y) / 2.0;

    // 1. Hover Feedback (Transparent Background normally)
    if is_hovered {
         ui.painter().rect_filled(
            visual_rect,
            egui::CornerRadius::same(radius as u8),
            colors.panel.linear_multiply(0.2), // Very subtle backing
        );
    }
    
    // 2. Oscillation Animation logic
    // We need time.
    let time = ui.ctx().input(|i| i.time);
    ui.ctx().request_repaint(); // Continuous animation
    
    // Sine wave: oscillate between 1.0 and 1.2 scale?
    // "Slightly oscillate"
    // period of maybe 2 seconds?
    let t = time * 3.0; // speed
    let osc = (t.sin() * 0.5 + 0.5) as f32; // 0.0 to 1.0
    // Modulation: +/- 10% size?
    let pulse = 1.0 + osc * 0.2; // 1.0 to 1.2
    
    // 3. Draw Dots (Twice as big -> radius 8.0)
    let center = visual_rect.center();
    let base_dot_radius = 8.0; 
    let current_dot_radius = base_dot_radius * pulse;
    
    let spacing = 24.0; // Increased spacing for larger dots
    
    // Ensure high contrast for dots
    let color = colors.text_primary;

    // Top dot
    ui.painter().circle_filled(
        center - egui::vec2(0.0, spacing),
        current_dot_radius,
        color
    );
    // Middle dot
    ui.painter().circle_filled(
        center,
        current_dot_radius,
        color
    );
    // Bottom dot
    ui.painter().circle_filled(
        center + egui::vec2(0.0, spacing),
        current_dot_radius,
        color
    );

    response
}
