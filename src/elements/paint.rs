use egui::{Color32, Pos2, Rect, Sense, Stroke, Vec2, emath::RectTransform};

#[derive(Default)]
pub struct Paint {
    max_width: f32,
    strokes: Vec<Vec<Pos2>>,
    current: Vec<Pos2>,
}

impl Paint {
    pub fn new(max_width: f32) -> Self {
        Self {
            max_width,
            ..Default::default()
        }
    }
}

impl egui::Widget for &mut Paint {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let scaled_width = ui.available_width().clamp(100.0, self.max_width);
        let height_ratio = 0.40595;
        let size = Vec2::new(scaled_width, scaled_width * height_ratio);
        let (response, painter) = ui.allocate_painter(size, Sense::drag());
        let rect = response.rect;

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
            self.strokes.push(std::mem::take(&mut self.current));
        }

        // drawing
        let stroke = Stroke::new(6.0, Color32::from_rgb(255, 0, 0));
        for line in self.strokes.iter().chain(std::iter::once(&self.current)) {
            if line.len() >= 2 {
                let pts: Vec<Pos2> = line.iter().map(|&p| to_screen * p).collect();
                painter.add(egui::Shape::line(pts, stroke));
            } else if let Some(&pt) = line.first() {
                painter.circle_filled(to_screen * pt, 3.0, Color32::RED);
            }
        }

        response
    }
}
