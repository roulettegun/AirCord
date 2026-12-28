//! Built-in Screenshot Editor for AirCord: crop, annotate (pen, arrow, box),
//! privacy blur/pixelate brush, undo/redo, and apply directly to a queued
//! image upload before sending.

use crate::app::RustCord;
use discord::model::{Id, UploadData};
use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, TextureOptions, Vec2, pos2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorTool {
    Pen,
    Arrow,
    Box,
    Blur,
    Crop,
}

pub struct ScreenshotEditor {
    pub channel: Id,
    pub uri: String,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub undo_stack: Vec<(u32, u32, Vec<u8>)>,
    pub redo_stack: Vec<(u32, u32, Vec<u8>)>,
    pub tool: EditorTool,
    pub color: Color32,
    pub stroke_px: f32,
    pub drag_start: Option<Pos2>,
    pub last_pt: Option<Pos2>,
    pub crop_rect: Option<(u32, u32, u32, u32)>,
    pub texture: Option<TextureHandle>,
    pub dirty_tex: bool,
}

impl ScreenshotEditor {
    pub fn from_bytes(channel: Id, uri: String, raw: &[u8]) -> Result<Self, String> {
        let img = image::load_from_memory(raw).map_err(|e| format!("Could not decode image: {e}"))?;
        let rgba8 = img.to_rgba8();
        let (width, height) = rgba8.dimensions();
        Ok(Self {
            channel,
            uri,
            width,
            height,
            rgba: rgba8.into_raw(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            tool: EditorTool::Pen,
            color: Color32::from_rgb(0xf0, 0x4e, 0x23),
            stroke_px: 4.0,
            drag_start: None,
            last_pt: None,
            crop_rect: None,
            texture: None,
            dirty_tex: true,
        })
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= 20 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push((self.width, self.height, self.rgba.clone()));
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) {
        if let Some((w, h, buf)) = self.undo_stack.pop() {
            self.redo_stack.push((self.width, self.height, std::mem::replace(&mut self.rgba, buf)));
            self.width = w;
            self.height = h;
            self.dirty_tex = true;
        }
    }

    pub fn redo(&mut self) {
        if let Some((w, h, buf)) = self.redo_stack.pop() {
            self.undo_stack.push((self.width, self.height, std::mem::replace(&mut self.rgba, buf)));
            self.width = w;
            self.height = h;
            self.dirty_tex = true;
        }
    }

    /// Crop the RGBA buffer to `(x, y, w, h)` clamped cleanly to image bounds.
    pub fn apply_crop(&mut self, x: u32, y: u32, w: u32, h: u32) {
        let x0 = x.min(self.width.saturating_sub(1));
        let y0 = y.min(self.height.saturating_sub(1));
        let cw = w.max(8).min(self.width.saturating_sub(x0));
        let ch = h.max(8).min(self.height.saturating_sub(y0));
        if cw == 0 || ch == 0 {
            return;
        }
        self.push_undo();
        let mut out = vec![0u8; (cw * ch * 4) as usize];
        for row in 0..ch {
            let src_start = (((y0 + row) * self.width + x0) * 4) as usize;
            let dst_start = ((row * cw) * 4) as usize;
            let len = (cw * 4) as usize;
            out[dst_start..dst_start + len].copy_from_slice(&self.rgba[src_start..src_start + len]);
        }
        self.width = cw;
        self.height = ch;
        self.rgba = out;
        self.crop_rect = None;
        self.dirty_tex = true;
    }

    /// Pixelate/blur a circular privacy brush region centered at `(cx, cy)`.
    pub fn apply_blur_brush(&mut self, cx: i32, cy: i32, radius: i32) {
        let block = 10_i32;
        let x0 = (cx - radius).max(0);
        let y0 = (cy - radius).max(0);
        let x1 = (cx + radius).min(self.width as i32 - 1);
        let y1 = (cy + radius).min(self.height as i32 - 1);
        let mut by = (y0 / block) * block;
        while by <= y1 {
            let mut bx = (x0 / block) * block;
            while bx <= x1 {
                let mut sum = [0u64; 4];
                let mut count = 0u64;
                for py in by..(by + block).min(self.height as i32) {
                    for px in bx..(bx + block).min(self.width as i32) {
                        let idx = ((py as u32 * self.width + px as u32) * 4) as usize;
                        for c in 0..4 {
                            sum[c] += u64::from(self.rgba[idx + c]);
                        }
                        count += 1;
                    }
                }
                if count > 0 {
                    let avg = [
                        (sum[0] / count) as u8,
                        (sum[1] / count) as u8,
                        (sum[2] / count) as u8,
                        (sum[3] / count) as u8,
                    ];
                    for py in by..(by + block).min(self.height as i32) {
                        for px in bx..(bx + block).min(self.width as i32) {
                            let dx = px - cx;
                            let dy = py - cy;
                            if dx * dx + dy * dy <= radius * radius {
                                let idx = ((py as u32 * self.width + px as u32) * 4) as usize;
                                self.rgba[idx..idx + 4].copy_from_slice(&avg);
                            }
                        }
                    }
                }
                bx += block;
            }
            by += block;
        }
        self.dirty_tex = true;
    }

    fn draw_disc(&mut self, cx: i32, cy: i32, r: i32, col: Color32) {
        let x0 = (cx - r).max(0);
        let y0 = (cy - r).max(0);
        let x1 = (cx + r).min(self.width as i32 - 1);
        let y1 = (cy + r).min(self.height as i32 - 1);
        let px_bytes = [col.r(), col.g(), col.b(), 255];
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = px - cx;
                let dy = py - cy;
                if dx * dx + dy * dy <= r * r {
                    let idx = ((py as u32 * self.width + px as u32) * 4) as usize;
                    self.rgba[idx..idx + 4].copy_from_slice(&px_bytes);
                }
            }
        }
        self.dirty_tex = true;
    }

    pub fn draw_line(&mut self, a: Pos2, b: Pos2, thickness: f32, col: Color32) {
        let steps = a.distance(b).ceil().max(1.0) as i32;
        let r = (thickness * 0.5).max(1.0) as i32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let x = (a.x + (b.x - a.x) * t).round() as i32;
            let y = (a.y + (b.y - a.y) * t).round() as i32;
            self.draw_disc(x, y, r, col);
        }
    }

    pub fn draw_arrow(&mut self, a: Pos2, b: Pos2, thickness: f32, col: Color32) {
        self.draw_line(a, b, thickness, col);
        let dir = b - a;
        let len = dir.length();
        if len < 4.0 {
            return;
        }
        let u = dir / len;
        let head = (thickness * 3.5).clamp(10.0, 28.0);
        let perp = Vec2::new(-u.y, u.x);
        let p1 = b - u * head + perp * (head * 0.5);
        let p2 = b - u * head - perp * (head * 0.5);
        self.draw_line(b, p1, thickness, col);
        self.draw_line(b, p2, thickness, col);
    }

    pub fn draw_rect(&mut self, a: Pos2, b: Pos2, thickness: f32, col: Color32) {
        let p1 = pos2(a.x.min(b.x), a.y.min(b.y));
        let p2 = pos2(a.x.max(b.x), a.y.min(b.y));
        let p3 = pos2(a.x.max(b.x), a.y.max(b.y));
        let p4 = pos2(a.x.min(b.x), a.y.max(b.y));
        self.draw_line(p1, p2, thickness, col);
        self.draw_line(p2, p3, thickness, col);
        self.draw_line(p3, p4, thickness, col);
        self.draw_line(p4, p1, thickness, col);
    }

    pub fn encode_png(&self) -> Result<Vec<u8>, String> {
        let img = image::RgbaImage::from_raw(self.width, self.height, self.rgba.clone())
            .ok_or_else(|| "Invalid RGBA dimensions".to_string())?;
        let mut buf = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut buf, image::ImageFormat::Png)
            .map_err(|e| format!("PNG encode failed: {e}"))?;
        Ok(buf.into_inner())
    }
}

impl RustCord {
    /// Open the built-in Screenshot Editor for a queued image upload.
    pub fn open_screenshot_editor(&mut self, channel: Id, uri: &str) {
        let bytes: Option<Vec<u8>> = self.uploads.get(&channel).and_then(|list| {
            list.iter().find(|u| u.uri == uri && u.is_image).and_then(|u| match &u.data {
                UploadData::Memory(b) => Some(b.to_vec()),
                UploadData::Disk(p) => std::fs::read(p).ok(),
                UploadData::Temporary(t) => std::fs::read(t.path()).ok(),
            })
        });
        let Some(raw) = bytes else {
            self.toast("No editable image found.", false);
            return;
        };
        match ScreenshotEditor::from_bytes(channel, uri.to_string(), &raw) {
            Ok(ed) => self.screenshot_editor = Some(ed),
            Err(e) => self.toast(e, false),
        }
    }

    /// Render the built-in Screenshot Editor modal when active.
    pub fn screenshot_editor_ui(&mut self, ctx: &egui::Context) {
        if let Some((ch, uri)) = ctx.data_mut(|d| d.remove_temp::<(Id, String)>(egui::Id::new("open_screenshot_editor_req"))) {
            self.open_screenshot_editor(ch, &uri);
        }
        // Global shortcut Cmd/Ctrl+Shift+E opens the editor on the first queued image.
        if self.screenshot_editor.is_none()
            && ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::E))
        {
            if let Some(ch) = self.current_channel {
                if let Some(uri) = self.uploads.get(&ch).and_then(|l| l.iter().find(|u| u.is_image).map(|u| u.uri.clone())) {
                    self.open_screenshot_editor(ch, &uri);
                }
            }
        }
        let Some(mut ed) = self.screenshot_editor.take() else { return };
        let t = self.theme.clone();
        let mut keep_open = true;
        let mut apply = false;

        egui::Window::new("AirCord Screenshot Editor")
            .id(egui::Id::new("aircord_screenshot_editor"))
            .collapsible(false)
            .resizable(true)
            .default_size(vec2(720.0, 540.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(t.bg_floating)
                    .stroke(Stroke::new(1.0_f32, t.border_subtle))
                    .rounding(10.0)
                    .inner_margin(12.0),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (tool, label) in [
                        (EditorTool::Pen, "Pen"),
                        (EditorTool::Arrow, "Arrow"),
                        (EditorTool::Box, "Box"),
                        (EditorTool::Blur, "Blur"),
                        (EditorTool::Crop, "Crop"),
                    ] {
                        if ui.selectable_label(ed.tool == tool, label).clicked() {
                            ed.tool = tool;
                        }
                    }
                    ui.separator();
                    ui.color_edit_button_srgba(&mut ed.color);
                    ui.add(egui::Slider::new(&mut ed.stroke_px, 2.0..=24.0).suffix(" px"));
                    ui.separator();
                    if ui.add_enabled(!ed.undo_stack.is_empty(), egui::Button::new("Undo")).clicked() {
                        ed.undo();
                    }
                    if ui.add_enabled(!ed.redo_stack.is_empty(), egui::Button::new("Redo")).clicked() {
                        ed.redo();
                    }
                    ui.label(RichText::new(format!("{}×{}", ed.width, ed.height)).size(11.5).color(t.text_muted));
                });
                ui.add_space(6.0);

                if ed.dirty_tex || ed.texture.is_none() {
                    let img = ColorImage::from_rgba_unmultiplied([ed.width as usize, ed.height as usize], &ed.rgba);
                    ed.texture = Some(ctx.load_texture("screenshot_editor_tex", img, TextureOptions::LINEAR));
                    ed.dirty_tex = false;
                }

                let avail = vec2(ui.available_width().max(320.0), (ui.available_height() - 44.0).max(240.0));
                let scale = (avail.x / ed.width as f32).min(avail.y / ed.height as f32).min(1.0);
                let disp = vec2(ed.width as f32 * scale, ed.height as f32 * scale);
                let (rect, resp) = ui.allocate_exact_size(disp, Sense::click_and_drag());
                if let Some(tex) = &ed.texture {
                    egui::Image::new((tex.id(), disp)).rounding(6.0).paint_at(ui, rect);
                }
                let (img_w, img_h) = (ed.width, ed.height);
                let to_img = |p: Pos2| -> Pos2 {
                    pos2(
                        ((p.x - rect.left()) / scale).clamp(0.0, (img_w - 1) as f32),
                        ((p.y - rect.top()) / scale).clamp(0.0, (img_h - 1) as f32),
                    )
                };

                if resp.drag_started() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let ip = to_img(p);
                        if matches!(ed.tool, EditorTool::Pen | EditorTool::Blur) {
                            ed.push_undo();
                        }
                        ed.drag_start = Some(ip);
                        ed.last_pt = Some(ip);
                    }
                }
                if resp.dragged() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        let ip = to_img(p);
                        match ed.tool {
                            EditorTool::Pen => {
                                if let Some(prev) = ed.last_pt {
                                    ed.draw_line(prev, ip, ed.stroke_px, ed.color);
                                }
                                ed.last_pt = Some(ip);
                            }
                            EditorTool::Blur => {
                                ed.apply_blur_brush(ip.x as i32, ip.y as i32, (ed.stroke_px * 2.5) as i32);
                                ed.last_pt = Some(ip);
                            }
                            EditorTool::Arrow | EditorTool::Box | EditorTool::Crop => {
                                if let Some(start) = ed.drag_start {
                                    let p0 = pos2(rect.left() + start.x * scale, rect.top() + start.y * scale);
                                    let p1 = pos2(rect.left() + ip.x * scale, rect.top() + ip.y * scale);
                                    let preview = Rect::from_two_pos(p0, p1);
                                    let stroke = Stroke::new(2.0_f32, if ed.tool == EditorTool::Crop { Color32::WHITE } else { ed.color });
                                    if ed.tool == EditorTool::Arrow {
                                        ui.painter().line_segment([p0, p1], stroke);
                                    } else {
                                        ui.painter().rect_stroke(preview, 0.0, stroke);
                                    }
                                }
                            }
                        }
                    }
                }
                if resp.drag_stopped() {
                    if let (Some(start), Some(p)) = (ed.drag_start.take(), resp.interact_pointer_pos()) {
                        let ip = to_img(p);
                        match ed.tool {
                            EditorTool::Arrow => {
                                ed.push_undo();
                                ed.draw_arrow(start, ip, ed.stroke_px, ed.color);
                            }
                            EditorTool::Box => {
                                ed.push_undo();
                                ed.draw_rect(start, ip, ed.stroke_px, ed.color);
                            }
                            EditorTool::Crop => {
                                let x = start.x.min(ip.x) as u32;
                                let y = start.y.min(ip.y) as u32;
                                let w = (start.x - ip.x).abs() as u32;
                                let h = (start.y - ip.y).abs() as u32;
                                if w >= 12 && h >= 12 {
                                    ed.apply_crop(x, y, w, h);
                                }
                            }
                            _ => {}
                        }
                    }
                    ed.last_pt = None;
                }

                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Apply to Upload").clicked() {
                        apply = true;
                        keep_open = false;
                    }
                    if ui.button("Cancel").clicked() || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        keep_open = false;
                    }
                });
            });

        if apply {
            match ed.encode_png() {
                Ok(png) => {
                    if let Some(u) = self.uploads.get_mut(&ed.channel).and_then(|list| list.iter_mut().find(|u| u.uri == ed.uri)) {
                        u.size = png.len() as u64;
                        u.data = UploadData::Memory(std::sync::Arc::from(png.as_slice()));
                        ctx.forget_image(&u.uri);
                        ctx.include_bytes(u.uri.clone(), png);
                        self.toast("Applied screenshot edits!", false);
                    }
                }
                Err(e) => self.toast(e, false),
            }
        }
        if keep_open {
            self.screenshot_editor = Some(ed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_and_blur_preserve_rgba_bounds() {
        let mut rgba = vec![0u8; 64 * 48 * 4];
        for px in rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[200, 100, 50, 255]);
        }
        let img = image::RgbaImage::from_raw(64, 48, rgba).unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img).write_to(&mut png, image::ImageFormat::Png).unwrap();

        let mut ed = ScreenshotEditor::from_bytes(Id(1), "bytes://test.png".into(), png.get_ref()).unwrap();
        ed.apply_blur_brush(32, 24, 10);
        assert_eq!(ed.rgba.len(), 64 * 48 * 4);
        ed.apply_crop(8, 8, 32, 24);
        assert_eq!((ed.width, ed.height), (32, 24));
        assert_eq!(ed.rgba.len(), 32 * 24 * 4);
        ed.undo();
        assert_eq!((ed.width, ed.height), (64, 48));
    }
}
