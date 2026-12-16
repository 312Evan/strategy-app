use egui::style;

pub struct Paint {
    width: f32,
    height: f32,
}

impl Paint {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
        }
    }
}

impl egui::Widget for Paint {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response{
        todo!()
    }
}
