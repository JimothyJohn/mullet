use egui::{Color32, FontFamily, RichText, Visuals};

/// The central theme manager.
///
/// Provides access to the `Colors` palette (light/dark) and handles
/// configuring the `egui::Context` with the appropriate visuals and fonts.
pub struct Theme;

/// A color palette definition for the application.
///
/// This struct holds all semantic color definitions used throughout styling.
#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: Color32,
    pub panel: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub accent: Color32,
    pub link: Color32,
    pub success: Color32, // Was Retro Green
    pub warning: Color32, // Was Retro Yellow
    pub error: Color32,   // Was Retro Red
}

impl Theme {
    // Earthy Light Palette
    pub const LIGHT: Colors = Colors {
        bg: Color32::from_rgb(242, 236, 228),    // #F2ECE4 Isabelline/Light Beige
        panel: Color32::from_rgb(230, 221, 208), // #E6DDD0 Bone/Darker Beige
        text_primary: Color32::from_rgb(62, 50, 38), // #3E3226 Dark Cafe Noir
        text_secondary: Color32::from_rgb(138, 126, 114), // #8A7E72 Taupe Gray
        accent: Color32::from_rgb(176, 141, 85), // #B08D55 Lion/Bronze
        link: Color32::from_rgb(122, 96, 70),    // #7A6046 Raw Umber
        success: Color32::from_rgb(149, 131, 104), // #958368 Muted Olive-Beige
        warning: Color32::from_rgb(201, 173, 119), // #C9AD77 Fallow
        error: Color32::from_rgb(166, 110, 88),    // #A66E58 Terra Cotta
    };

    // Earthy Dark Palette
    pub const DARK: Colors = Colors {
        bg: Color32::from_rgb(38, 34, 29),              // #26221D Very Dark Bistre
        panel: Color32::from_rgb(51, 45, 38),           // #332D26 Dark Charcoal/Brown
        text_primary: Color32::from_rgb(230, 221, 208), // #E6DDD0 Bone
        text_secondary: Color32::from_rgb(157, 145, 131), // #9D9183 Grullo
        accent: Color32::from_rgb(194, 166, 118),       // #C2A676 Ecru/Gold
        link: Color32::from_rgb(189, 183, 107),         // #BDB76B Dark Khaki (Keeping existing for now or adjust)
        success: Color32::from_rgb(143, 188, 143),      // Dark Sea Green
        warning: Color32::from_rgb(222, 184, 135),      // Burlywood
        error: Color32::from_rgb(205, 92, 92),          // Indian Red
    };

    /// Get the active color palette based on the dark mode flag.
    pub fn get(dark_mode: bool) -> Colors {
        if dark_mode { Self::DARK } else { Self::LIGHT }
    }

    pub fn configure(ctx: &egui::Context, dark_mode: bool) {
        let colors = Self::get(dark_mode);

        let mut visuals = if dark_mode {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        visuals.panel_fill = colors.panel;
        visuals.window_fill = colors.bg;
        visuals.widgets.noninteractive.bg_fill = colors.panel;
        visuals.hyperlink_color = colors.link;
        visuals.selection.bg_fill = colors.accent;

        // Customizing window/panel strokes if needed for "earthy" feel
        // visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, colors.text_secondary);

        ctx.set_visuals(visuals);

        // Font setup (Keeping existing)
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "Comfortaa".to_owned(),
            egui::FontData::from_static(include_bytes!("../../assets/fonts/Comfortaa-Regular.ttf"))
                .into(),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "Comfortaa".to_owned());

        ctx.set_fonts(fonts);
    }

    pub fn h1(text: &str, colors: &Colors) -> RichText {
        RichText::new(text)
            .size(32.0)
            .color(colors.text_primary)
            .strong()
            .family(FontFamily::Proportional)
    }

    pub fn h2(text: &str, colors: &Colors) -> RichText {
        RichText::new(text)
            .size(24.0)
            .color(colors.text_primary)
            .family(FontFamily::Proportional)
    }

    pub fn param_label(text: &str, colors: &Colors) -> RichText {
        RichText::new(text).color(colors.text_secondary).size(14.0)
    }
}
