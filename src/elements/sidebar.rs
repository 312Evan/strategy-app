use egui::Color32;

pub struct SidebarButton<'a> {
    icon: egui::Image<'a>,
    tooltip: String,
    action: Box<dyn FnMut() + 'a>,
}

impl<'a> SidebarButton<'a> {
    pub fn new<F>(icon: egui::Image<'a>, tooltip: &str, action: F) -> Self
    where
        F: FnMut() + 'a,
    {
        Self {
            icon,
            tooltip: tooltip.to_string(),
            action: Box::new(action),
        }
    }
}

impl<'a> egui::Widget for &mut SidebarButton<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let size = egui::vec2(ui.available_width(), ui.available_width());
        let button = egui::Button::new(self.icon.clone().tint(Color32::from_rgb(124, 126, 143)))
            .corner_radius(15);
        let response = ui.add_sized(size, button)
        .on_hover_text(self.tooltip.clone());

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
            width: 60.0,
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
