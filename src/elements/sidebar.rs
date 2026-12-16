pub struct SidebarButton<'a> {
    text: &'a str,
    action: Box<dyn FnMut() + 'a>,
}

impl<'a> SidebarButton<'a> {
    pub fn new<F>(text: &'a str, action: F) -> Self
    where
        F: FnMut() + 'a,
    {
        Self {
            text,
            action: Box::new(action),
        }
    }
}

impl<'a> egui::Widget for &mut SidebarButton<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let size = egui::vec2(ui.available_width(), 32.0);
        let button = egui::Button::new(self.text);
        let response = ui.add_sized(size, button);

        if response.clicked() {
            (self.action)();
        }

        response
    }
}

pub struct Sidebar<'a> {
    width: f32,
    sidebar_buttons: Vec<SidebarButton<'a>>,
}

impl<'a> Sidebar<'a> {
    pub fn new(sidebar_buttons: Vec<SidebarButton<'a>>) -> Self {
        Self {
            width: 120.0,
            sidebar_buttons,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("sidebar")
            .resizable(false)
            .default_size(self.width)
            .show(ui, |ui| {
                for button in &mut self.sidebar_buttons {
                    ui.add(button);
                }
            });
                
    }
}
