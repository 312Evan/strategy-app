pub struct SidebarButton<'a> {
    text: &'a str,
}

impl<'a> SidebarButton<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text}
    }
}

impl<'a> egui::Widget for SidebarButton<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let size = egui::vec2(ui.available_width(), 32.0);
        let button = egui::Button::new(self.text);
        let response = ui.add_sized(size, button);

        if response.clicked() {
            todo!("Create SidebarButton function execution system");
        }
        response
    }
}

pub struct Sidebar {
    width: f32,
}

impl Sidebar {
    pub fn new() -> Self {
        Self { width: 120.0 }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("sidebar")
            .resizable(false)
            .default_size(self.width)
            .show(ui, |ui| {
                ui.add(SidebarButton::new("Home"));
            });
    }

}