//! Full Visual Theme Editor for AirCord: custom hex colors, fonts, font
//! scaling, spacing/corner radius, blur/opacity, and 1-click export/import to
//! `.theme.css` or `.aircord-theme.json`.

use crate::app::RustCord;
use crate::style::Theme;
use eframe::egui::{self, Color32, RichText, TextEdit, Ui, vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VisualThemeDraft {
    pub name: String,
    pub bg_primary: String,
    pub bg_secondary: String,
    pub bg_tertiary: String,
    pub bg_floating: String,
    pub input_bg: String,
    pub text_normal: String,
    pub text_muted: String,
    pub accent: String,
    pub danger: String,
    pub font_family: String,
    pub font_scale: f32,
    pub corner_radius: f32,
    pub spacing_scale: f32,
    pub transparency: f32,
}

impl Default for VisualThemeDraft {
    fn default() -> Self {
        Self {
            name: "My AirCord Theme".into(),
            bg_primary: "#1a1a1e".into(),
            bg_secondary: "#121214".into(),
            bg_tertiary: "#0c0c0e".into(),
            bg_floating: "#222227".into(),
            input_bg: "#26262c".into(),
            text_normal: "#f2f3f5".into(),
            text_muted: "#949ba4".into(),
            accent: "#f04e23".into(),
            danger: "#da373c".into(),
            font_family: "Inter".into(),
            font_scale: 1.0,
            corner_radius: 8.0,
            spacing_scale: 1.0,
            transparency: 0.0,
        }
    }
}

impl VisualThemeDraft {
    pub fn to_css(&self) -> String {
        let font_line = if self.font_family.trim().is_empty() {
            String::new()
        } else {
            format!("  --font-primary: \"{}\", sans-serif;\n", self.font_family.trim())
        };
        format!(
            "/**\n * @name {}\n * @author AirCord Visual Theme Editor\n * @version 1.0\n */\n:root {{\n\
             \x20 --background-primary: {};\n\
             \x20 --background-secondary: {};\n\
             \x20 --background-tertiary: {};\n\
             \x20 --background-floating: {};\n\
             \x20 --channeltextarea-background: {};\n\
             \x20 --text-normal: {};\n\
             \x20 --text-muted: {};\n\
             \x20 --brand-experiment: {};\n\
             \x20 --status-danger: {};\n\
             {}}}\n",
            self.name.trim(),
            self.bg_primary.trim(),
            self.bg_secondary.trim(),
            self.bg_tertiary.trim(),
            self.bg_floating.trim(),
            self.input_bg.trim(),
            self.text_normal.trim(),
            self.text_muted.trim(),
            self.accent.trim(),
            self.danger.trim(),
            font_line
        )
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}

fn parse_hex(s: &str) -> Option<Color32> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

fn color_hex_row(ui: &mut Ui, label: &str, hex: &mut String, t: &Theme) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let mut c = parse_hex(hex).unwrap_or(t.accent);
        if ui.color_edit_button_srgba(&mut c).changed() {
            *hex = format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
            changed = true;
        }
        ui.label(RichText::new(format!("{label:<16}")).size(12.5).color(t.text_normal));
        if ui.add(TextEdit::singleline(hex).desired_width(86.0)).changed() {
            changed = true;
        }
    });
    changed
}

impl RustCord {
    pub(super) fn visual_theme_editor_ui(&mut self, ui: &mut Ui, t: &Theme) {
        let draft_id = egui::Id::new("aircord_visual_theme_draft");
        let import_id = egui::Id::new("aircord_visual_theme_import");
        let mut draft = ui.ctx().data(|d| d.get_temp::<VisualThemeDraft>(draft_id).unwrap_or_default());
        let mut import_buf = ui.ctx().data(|d| d.get_temp::<String>(import_id).unwrap_or_default());
        let mut dirty = false;

        egui::CollapsingHeader::new(RichText::new("Visual Theme Editor").strong().size(14.0).color(t.header_primary))
            .id_salt("aircord_visual_theme_editor")
            .default_open(false)
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Theme Name").size(12.5).color(t.text_muted));
                    ui.add(TextEdit::singleline(&mut draft.name).desired_width(200.0));
                });
                ui.add_space(6.0);
                dirty |= color_hex_row(ui, "Chat Background", &mut draft.bg_primary, t);
                dirty |= color_hex_row(ui, "Channel Sidebar", &mut draft.bg_secondary, t);
                dirty |= color_hex_row(ui, "Server Rail", &mut draft.bg_tertiary, t);
                dirty |= color_hex_row(ui, "Popouts / Menus", &mut draft.bg_floating, t);
                dirty |= color_hex_row(ui, "Message Input", &mut draft.input_bg, t);
                dirty |= color_hex_row(ui, "Primary Text", &mut draft.text_normal, t);
                dirty |= color_hex_row(ui, "Muted Text", &mut draft.text_muted, t);
                dirty |= color_hex_row(ui, "Accent / Brand", &mut draft.accent, t);
                dirty |= color_hex_row(ui, "Danger / Red", &mut draft.danger, t);

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Font Family").size(12.5).color(t.text_muted));
                    if ui.add(TextEdit::singleline(&mut draft.font_family).desired_width(160.0)).changed() {
                        dirty = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Font Size Scale").size(12.5).color(t.text_muted));
                    if ui.add(egui::Slider::new(&mut draft.font_scale, 0.8..=1.4).suffix("x")).changed() {
                        self.prefs.zoom = draft.font_scale;
                        self.save_prefs();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Corner Radius").size(12.5).color(t.text_muted));
                    ui.add(egui::Slider::new(&mut draft.corner_radius, 0.0..=16.0).suffix(" px"));
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Spacing Scale").size(12.5).color(t.text_muted));
                    ui.add(egui::Slider::new(&mut draft.spacing_scale, 0.8..=1.4).suffix("x"));
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Glass Transparency").size(12.5).color(t.text_muted));
                    if ui.add(egui::Slider::new(&mut draft.transparency, 0.0..=1.0)).changed() {
                        self.prefs.glass_transparency = draft.transparency;
                        self.save_prefs();
                        self.apply_theme();
                    }
                });

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    if ui.button("Apply Live").clicked() || dirty {
                        self.quick_css_input = draft.to_css();
                        self.save_quick_css();
                    }
                    if ui.button("Save as .theme.css").clicked() {
                        if let Ok(dir) = crate::theme_files::ensure_dir() {
                            let safe: String = draft
                                .name
                                .chars()
                                .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
                                .collect();
                            let file = dir.join(format!("{}.theme.css", if safe.is_empty() { "custom" } else { &safe }));
                            if std::fs::write(&file, draft.to_css()).is_ok() {
                                self.toast(format!("Saved {}", file.file_name().unwrap_or_default().to_string_lossy()), false);
                                self.theme_extra.local = None;
                            }
                        }
                    }
                    if ui.button("Copy JSON").clicked() {
                        if let Ok(json) = draft.to_json() {
                            ui.ctx().copy_text(json);
                            self.toast("Copied theme JSON to clipboard", false);
                        }
                    }
                    if ui.button("Reset").clicked() {
                        draft = VisualThemeDraft::default();
                        self.quick_css_input = draft.to_css();
                        self.save_quick_css();
                    }
                });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add(TextEdit::singleline(&mut import_buf).hint_text("Paste .aircord-theme.json here to import…").desired_width(240.0));
                    if ui.button("Import JSON").clicked() {
                        match VisualThemeDraft::from_json(&import_buf) {
                            Ok(parsed) => {
                                draft = parsed;
                                self.quick_css_input = draft.to_css();
                                self.save_quick_css();
                                self.toast("Imported visual theme!", false);
                            }
                            Err(_) => self.toast("Invalid theme JSON", false),
                        }
                    }
                });
            });

        ui.ctx().data_mut(|d| {
            d.insert_temp(draft_id, draft);
            d.insert_temp(import_id, import_buf);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_theme_roundtrips_json_and_emits_valid_css() {
        let mut d = VisualThemeDraft::default();
        d.name = "Ember Night".into();
        d.accent = "#f04e23".into();
        let json = d.to_json().unwrap();
        let back = VisualThemeDraft::from_json(&json).unwrap();
        assert_eq!(back.name, "Ember Night");
        assert_eq!(back.accent, "#f04e23");
        let css = back.to_css();
        assert!(css.contains("--brand-experiment: #f04e23;"));
        let tr = rencord::theme::translate(&css);
        assert!(tr.palette.get("accent").is_some());
        assert!(tr.palette.get("bg_primary").is_some());
    }
}
