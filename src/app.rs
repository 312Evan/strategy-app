use crate::elements::sidebar::{Sidebar, SidebarButton};

#[derive(Default)]
pub struct App {}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for App{
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
       egui::CentralPanel::default().show(ui, |ui| {
           ui.heading("Hello World!");
           let mut sidebar_buttons: Vec<SidebarButton> = Vec::new();
           sidebar_buttons.push(SidebarButton::new("Home", || println!("home")));
           sidebar_buttons.push(SidebarButton::new("Field", || println!("field")));
           let mut sidetab = Sidebar::new(sidebar_buttons);
           sidetab.show(ui);
       });
   }
}