use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2, emath::RectTransform};

// TODO: I'd like to change this in the future to use a custom type for strokes that stores color to reduce complexity
#[derive(Default)]
pub struct Paint {
    max_width: f32,
    red_strokes: Vec<Vec<Pos2>>,
    blue_strokes: Vec<Vec<Pos2>>,
    red: bool,
    current: Vec<Pos2>,
    visible: bool,
}

impl Paint {
    pub fn new(max_width: f32) -> Self {
        Self {
            max_width,
            red: true,
            ..Default::default()
        }
    }

    pub fn visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

impl egui::Widget for &mut Paint {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let scaled_width = ui.available_width().clamp(100.0, self.max_width);
        let height_ratio = 0.40595;
        let size = Vec2::new(scaled_width, scaled_width * height_ratio);
        let (response, painter) = ui.allocate_painter(size, Sense::drag());
        let rect = response.rect;
        if (self.visible) {
            // background
            painter.rect_filled(rect, 8.0, Color32::from_rgb(255, 255, 255));

            egui::Image::new(egui::include_image!("../assets/field_images/field2026.png"))
                .corner_radius(8.0)
                .paint_at(ui, rect);

            let to_screen = RectTransform::from_to(
                Rect::from_min_size(Pos2::ZERO, Vec2::splat(1.0)),
                response.rect,
            );
            let from_screen = to_screen.inverse();

            // track drag input
            if let Some(pos) = response.interact_pointer_pos() {
                let norm = from_screen * pos;
                if self.current.last() != Some(&norm) {
                    self.current.push(norm);
                }
            }

            if response.drag_stopped() && !self.current.is_empty() {
                let finished_stroke = std::mem::take(&mut self.current);
                if self.red {
                    self.red_strokes.push(finished_stroke);
                } else {
                    self.blue_strokes.push(finished_stroke);
                }
            }

            // drawing red/blue
            let draw_line = |line: &[Pos2], color: Color32| {
                if line.len() >= 2 {
                    let pts: Vec<Pos2> = line.iter().map(|&p| to_screen * p).collect();
                    painter.add(egui::Shape::line(pts, Stroke::new(6.0, color)));
                } else if let Some(&pt) = line.first() {
                    painter.circle_filled(to_screen * pt, 3.0, color);
                }
            };

            for stroke in &self.red_strokes {
                draw_line(stroke, Color32::RED);
            }

            for stroke in &self.blue_strokes {
                draw_line(stroke, Color32::BLUE);
            }

            // drawing preview
            if !self.current.is_empty() {
                let active_color = if self.red {
                    Color32::RED
                } else {
                    Color32::BLUE
                };
                draw_line(&self.current, active_color);
            }

            // color selectors
            ui.horizontal(|ui| {
                let red_button = egui::Button::new("")
                    .fill(Color32::RED)
                    .corner_radius(100)
                    .stroke(Stroke::new(2.0, Color32::from_rgb(140, 0, 10)));
                let size = egui::vec2(42.0, 42.0);
                let red_response = ui.add_sized(size, red_button);
                if red_response.clicked() {
                    self.red = true;
                } else if red_response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }

                let blue_button = egui::Button::new("")
                    .fill(Color32::BLUE)
                    .corner_radius(100)
                    .stroke(Stroke::new(2.0, Color32::from_rgb(10, 0, 140)));
                let size = egui::vec2(42.0, 42.0);
                let blue_response = ui.add_sized(size, blue_button);
                if blue_response.clicked() {
                    self.red = false;
                } else if blue_response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            });
        }

        response
    }
}
