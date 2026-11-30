use crate::{
    device::DeviceState,
    model::{self, Frame, Project, Rgb, hi75_layout},
};
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Brush,
    Eraser,
    Fill,
    Eyedropper,
}

pub struct StudioApp {
    project: Project,
    frame: usize,
    selected: Vec<usize>,
    color: Color32,
    tool: Tool,
    playing: bool,
    elapsed: f32,
    undo: Vec<Project>,
    redo: Vec<Project>,
    device: DeviceState,
    status: String,
    speed: f32,
}

impl StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        #[cfg(windows)]
        if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "windows-segoe-ui".into(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                if let Some(chain) = fonts.families.get_mut(&family) {
                    chain.push("windows-segoe-ui".into());
                }
            }
            cc.egui_ctx.set_fonts(fonts);
        }

        let mut style = (*cc.egui_ctx.style_of(egui::Theme::Light)).clone();
        style.visuals = egui::Visuals::light();
        style.visuals.panel_fill = Color32::from_rgb(241, 245, 250);
        style.visuals.window_fill = Color32::WHITE;
        style.visuals.extreme_bg_color = Color32::WHITE;
        style.visuals.faint_bg_color = Color32::from_rgb(232, 238, 246);
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(38, 49, 65);
        style.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(38, 49, 65);
        style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(211, 232, 239);
        style.visuals.widgets.active.bg_fill = Color32::from_rgb(154, 215, 220);
        style.visuals.selection.bg_fill = Color32::from_rgb(66, 174, 187);
        for font in style.text_styles.values_mut() {
            font.size += 4.0;
        }
        style.spacing.item_spacing = Vec2::new(10.0, 9.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        cc.egui_ctx.set_style_of(egui::Theme::Light, style.clone());
        cc.egui_ctx.set_style_of(egui::Theme::Dark, style);
        cc.egui_ctx.set_theme(egui::Theme::Light);
        cc.egui_ctx
            .set_global_style((*cc.egui_ctx.style_of(egui::Theme::Light)).clone());

        let device = DeviceState::new();
        Self {
            project: Project::default(),
            frame: 0,
            selected: vec![],
            color: Color32::from_rgb(30, 220, 190),
            tool: Tool::Brush,
            playing: false,
            elapsed: 0.0,
            undo: vec![],
            redo: vec![],
            device,
            status: "Sẵn sàng · chỉnh sửa và xem trước trong ứng dụng".into(),
            speed: 1.0,
        }
    }

    fn snapshot(&mut self) {
        self.undo.push(self.project.clone());
        if self.undo.len() > 50 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn rgb(&self) -> Rgb {
        Rgb {
            r: self.color.r(),
            g: self.color.g(),
            b: self.color.b(),
        }
    }

    fn paint_selected(&mut self) {
        if self.selected.is_empty() {
            self.status = "Chọn phím trên sơ đồ trước.".into();
            return;
        }
        self.snapshot();
        let color = self.rgb();
        for &index in &self.selected {
            if index < model::KEY_COUNT {
                self.project.frames[self.frame].colors[index] = color;
            }
        }
    }

    fn save_as(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Dự án HI75 RGB", &["json"])
            .set_file_name("animation-hi75c.json")
            .save_file()
        else {
            return;
        };
        match crate::project_io::save(&path, &self.project) {
            Ok(()) => self.status = "Đã lưu dự án JSON".into(),
            Err(error) => self.status = error,
        }
    }

    fn open(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Dự án HI75 RGB", &["json"])
            .pick_file()
        else {
            return;
        };
        match crate::project_io::load(&path) {
            Ok(project) => {
                self.project = project;
                self.frame = 0;
                self.selected.clear();
                self.status = "Đã mở dự án".into();
            }
            Err(error) => self.status = error,
        }
    }

    fn add_frame(&mut self, duplicate: bool) {
        self.snapshot();
        let new_frame = if duplicate {
            self.project.frames[self.frame].clone()
        } else {
            Frame::blank(self.project.frames.len())
        };
        let insert_at = self.frame + 1;
        self.project.frames.insert(insert_at, new_frame);
        self.frame = insert_at;
    }

    fn click_key(&mut self, led: usize, shift: bool) {
        match self.tool {
            Tool::Brush => {
                if shift {
                    if self.selected.contains(&led) {
                        self.selected.retain(|index| *index != led);
                    } else {
                        self.selected.push(led);
                    }
                } else {
                    self.selected = vec![led];
                }
                self.snapshot();
                self.project.frames[self.frame].colors[led] = self.rgb();
            }
            Tool::Eraser => {
                self.snapshot();
                self.project.frames[self.frame].colors[led] = Rgb::BLACK;
            }
            Tool::Fill => {
                self.snapshot();
                let color = self.rgb();
                let mut targets: Vec<usize> = if self.selected.is_empty() {
                    hi75_layout().into_iter().map(|key| key.led).collect()
                } else {
                    self.selected.clone()
                };
                if !targets.contains(&led) {
                    targets.push(led);
                }
                for index in targets {
                    self.project.frames[self.frame].colors[index] = color;
                }
                if !self.selected.contains(&led) {
                    self.selected.push(led);
                }
            }
            Tool::Eyedropper => {
                let color = self.project.frames[self.frame].colors[led];
                self.color = Color32::from_rgb(color.r, color.g, color.b);
                if !self.selected.contains(&led) {
                    self.selected = vec![led];
                }
            }
        }
    }

    fn keyboard(&mut self, ui: &mut egui::Ui) {
        let keys = hi75_layout();
        let max_x = keys.iter().map(|key| key.x + key.w).fold(0.0, f32::max);
        let available = ui.available_width();
        let scale = (available / max_x).clamp(42.0, 54.0);
        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(max_x * scale + 4.0, 7.05 * scale),
            egui::Sense::hover(),
        );
        let painter = ui.painter_at(rect);
        let key_height = scale * 0.98;

        for key in keys {
            let key_rect = egui::Rect::from_min_size(
                rect.min + Vec2::new(key.x * scale, key.y * scale),
                Vec2::new(key.w * scale - 3.0, key_height),
            );
            let rgb = self.project.frames[self.frame].colors[key.led];
            let fill = Color32::from_rgb(rgb.r, rgb.g, rgb.b);
            let is_selected = self.selected.contains(&key.led);
            let fill = if fill == Color32::BLACK {
                Color32::from_rgb(40, 45, 56)
            } else {
                fill
            };

            painter.rect_filled(key_rect, 6.0, fill);
            painter.rect_stroke(
                key_rect,
                6.0,
                Stroke::new(
                    if is_selected { 2.5 } else { 1.0 },
                    if is_selected {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(76, 84, 98)
                    },
                ),
                egui::StrokeKind::Inside,
            );
            painter.text(
                key_rect.center(),
                egui::Align2::CENTER_CENTER,
                key.label,
                egui::FontId::proportional((scale * 0.22).clamp(13.0, 17.0)),
                if fill == Color32::from_rgb(40, 45, 56) {
                    Color32::from_rgb(192, 202, 216)
                } else {
                    Color32::BLACK
                },
            );

            if ui
                .interact(
                    key_rect,
                    ui.make_persistent_id(key.led),
                    egui::Sense::click(),
                )
                .clicked()
            {
                self.click_key(key.led, ui.input(|input| input.modifiers.shift));
            }
        }
    }

    fn undo(&mut self) {
        if let Some(project) = self.undo.pop() {
            self.redo.push(self.project.clone());
            self.project = project;
            self.frame = self.frame.min(self.project.frames.len() - 1);
        }
    }

    fn redo(&mut self) {
        if let Some(project) = self.redo.pop() {
            self.undo.push(self.project.clone());
            self.project = project;
            self.frame = self.frame.min(self.project.frames.len() - 1);
        }
    }

    fn snapshot_before_frame_edit(&mut self, old_name: String, old_duration: u32) {
        let mut before = self.project.clone();
        before.frames[self.frame].name = old_name;
        before.frames[self.frame].duration_ms = old_duration;
        self.undo.push(before);
        self.redo.clear();
    }

    fn show_timeline(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Timeline");
            if ui.button("+ Frame").clicked() {
                self.add_frame(false);
            }
            if ui.button("Nhân đôi").clicked() {
                self.add_frame(true);
            }
            if ui.button("Xóa frame").clicked() && self.project.frames.len() > 1 {
                self.snapshot();
                self.project.frames.remove(self.frame);
                self.frame = self.frame.min(self.project.frames.len() - 1);
            }
            if ui.button("Nội suy 3 frame").clicked() && self.project.frames.len() >= 2 {
                self.snapshot();
                let a = self.project.frames[self.frame].clone();
                let b = self.project.frames[(self.frame + 1) % self.project.frames.len()].clone();
                let middle = model::interpolate(&a, &b, 3);
                for (offset, frame) in middle.into_iter().enumerate() {
                    self.project.frames.insert(self.frame + 1 + offset, frame);
                }
            }
            ui.checkbox(&mut self.project.loop_animation, "Lặp");
            ui.add(egui::Slider::new(&mut self.speed, 0.1..=3.0).text("Tốc độ"));
        });

        ui.horizontal_wrapped(|ui| {
            for index in 0..self.project.frames.len() {
                let frame = &self.project.frames[index];
                let label = format!("{} · {} ms", frame.name, frame.duration_ms);
                if ui.selectable_label(self.frame == index, label).clicked() {
                    self.frame = index;
                    self.elapsed = 0.0;
                }
            }
        });

        let old_name = self.project.frames[self.frame].name.clone();
        let old_duration = self.project.frames[self.frame].duration_ms;
        let mut changed = false;
        if let Some(frame) = self.project.frames.get_mut(self.frame) {
            ui.horizontal(|ui| {
                ui.label("Tên:");
                changed |= ui.text_edit_singleline(&mut frame.name).changed();
                ui.label("Thời lượng:");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut frame.duration_ms)
                            .range(20..=10_000)
                            .suffix(" ms"),
                    )
                    .changed();
            });
        }
        if changed {
            self.snapshot_before_frame_edit(old_name, old_duration);
        }
    }
}

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.playing {
            let delta = ctx.input(|input| input.stable_dt);
            self.elapsed += delta * self.speed;
            while self.playing {
                let duration = self.project.frames[self.frame].duration_ms as f32 / 1000.0;
                if self.elapsed < duration {
                    break;
                }
                self.elapsed -= duration;
                if self.frame + 1 < self.project.frames.len() {
                    self.frame += 1;
                } else if self.project.loop_animation {
                    self.frame = 0;
                } else {
                    self.playing = false;
                    self.elapsed = 0.0;
                }
            }
            ctx.request_repaint();
        }

        let content_width = ui.available_width();
        ui.style_mut().visuals = egui::Visuals::light();
        ui.style_mut().visuals.panel_fill = Color32::from_rgb(241, 245, 250);
        ui.style_mut().visuals.window_fill = Color32::WHITE;
        ui.style_mut().visuals.faint_bg_color = Color32::from_rgb(232, 238, 246);
        let canvas = ui.max_rect();
        ui.painter()
            .rect_filled(canvas, 0.0, Color32::from_rgb(241, 245, 250));
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    RichText::new("HI75C RGB Studio").color(Color32::from_rgb(97, 219, 220)),
                );
                ui.label("LEOBOG HI75C dây · Trình vẽ animation");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Mở JSON").clicked() {
                        self.open();
                    }
                    if ui.button("Lưu dự án").clicked() {
                        self.save_as();
                    }
                    if ui.button("Làm lại").clicked() {
                        self.redo();
                    }
                    if ui.button("Hoàn tác").clicked() {
                        self.undo();
                    }
                });
            });

            ui.add_space(5.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(content_width);
                ui.horizontal(|ui| {
                    let preview = egui::Button::new(
                        RichText::new(if self.playing {
                            "TẠM DỪNG XEM TRƯỚC"
                        } else {
                            "XEM TRƯỚC"
                        })
                        .size(20.0)
                        .strong(),
                    )
                    .fill(Color32::from_rgb(22, 132, 151));
                    if ui.add_sized([230.0, 48.0], preview).clicked() {
                        self.playing = !self.playing;
                        self.elapsed = 0.0;
                    }
                    if ui.button("Dừng").clicked() {
                        self.playing = false;
                        self.frame = 0;
                        self.elapsed = 0.0;
                    }
                    ui.separator();
                    ui.colored_label(Color32::from_rgb(246, 196, 91), "● Xem trước chỉ trong app");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Quét USB").clicked() {
                            self.device.scan();
                        }
                        ui.add_enabled(false, egui::Button::new("Kết nối HID"))
                            .on_hover_text("Chưa xác định interface RGB; app chưa mở handle hay gửi lệnh.");
                        let brief_status = if self.device.status.starts_with("Windows thấy ứng viên")
                            || self.device.status.starts_with("Windows/HIDAPI thấy ứng viên")
                            || self.device.status.starts_with("Đã thấy ứng viên")
                        {
                            "USB: thấy ứng viên"
                        } else if self.device.status.starts_with("Không thấy") {
                            "USB: chưa thấy"
                        } else if self.device.status.contains("lỗi")
                            || self.device.status.starts_with("Không thể")
                        {
                            "USB: lỗi quét"
                        } else {
                            "USB: chưa quét"
                        };
                        ui.label(brief_status).on_hover_text(&self.device.status);
                    });
                });
            });

            ui.add_space(7.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(content_width);
                ui.horizontal(|ui| {
                    ui.heading("Bàn phím");
                    ui.label(format!(
                        "Frame {} / {}",
                        self.frame + 1,
                        self.project.frames.len()
                    ));
                    ui.label("· Bấm phím để tô, giữ Shift để chọn nhiều");
                });
                egui::ScrollArea::vertical()
                    .max_height(390.0)
                    .min_scrolled_height(375.0)
                    .auto_shrink(false)
                    .show(ui, |ui| self.keyboard(ui));
            });

            ui.add_space(7.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(content_width);
                ui.horizontal_wrapped(|ui| {
                    ui.strong("Công cụ");
                    for (tool, name) in [
                        (Tool::Brush, "Cọ tô"),
                        (Tool::Eraser, "Tẩy"),
                        (Tool::Fill, "Đổ màu"),
                        (Tool::Eyedropper, "Lấy mẫu màu"),
                    ] {
                        if ui.selectable_label(self.tool == tool, name).clicked() {
                            self.tool = tool;
                        }
                    }
                    ui.separator();
                    ui.label("Màu đang chọn:");
                    ui.color_edit_button_srgba(&mut self.color);
                    if ui.button("Tô màu lên phím đã chọn").clicked() {
                        self.paint_selected();
                    }
                    if ui.button("Bỏ chọn").clicked() {
                        self.selected.clear();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.strong("Tạo màu nhanh");
                    for (index, name) in ["Màu phẳng", "Rainbow", "Sóng", "Chạy màu"]
                        .iter()
                        .enumerate()
                    {
                        if ui.button(*name).clicked() {
                            self.snapshot();
                            self.project.frames[self.frame].colors =
                                model::effect_colors(index, &hi75_layout(), self.rgb());
                        }
                    }
                    if ui.button("Xóa màu frame").clicked() {
                        self.snapshot();
                        self.project.frames[self.frame].colors.fill(Rgb::BLACK);
                    }
                    ui.separator();
                    ui.label(format!(
                        "Đã chọn {} phím · {}",
                        self.selected.len(),
                        self.status
                    ));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Thiết bị:");
                    ui.colored_label(
                        Color32::from_rgb(246, 196, 91),
                        "Giao thức RGB từng phím chưa xác minh; áp dụng lên bàn phím đang khóa.",
                    );
                    ui.add_enabled(false, egui::Button::new("Áp dụng lên bàn phím"));
                    ui.add_enabled(false, egui::Button::new("Khôi phục hiệu ứng mặc định"));
                });
                ui.collapsing("Chi tiết chẩn đoán USB (chỉ đọc)", |ui| {
                    ui.label(&self.device.status);
                    for line in &self.device.diagnostics {
                        ui.label(line);
                    }
                    ui.label("Nếu LEOBOG ONE đang mở, tự đóng ứng dụng đó rồi bấm Quét USB. HI75C dây và Pro chưa được phân biệt chỉ bằng VID/PID; app không tự đóng chương trình hay đổi driver.");
                });
            });

            ui.add_space(7.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_min_width(content_width);
                self.show_timeline(ui);
            });
        });
    }
}
