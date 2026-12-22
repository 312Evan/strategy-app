use egui::{Image, include_image};

use crate::{elements::{
    paint::Paint,
    sidebar::{Sidebar, SidebarButton},
}};

pub struct App {
    paint: Paint,
}

impl Default for App {
    fn default() -> Self {
        Self {
            paint: Paint::new(900.0),
        }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("2068 Analysis");

            // Sidebar
            let mut sidebar_buttons: Vec<SidebarButton> = Vec::new();
            sidebar_buttons.push(SidebarButton::new(Image::new(include_image!("assets/icons/house.svg")), "Home", || println!("home")));
            sidebar_buttons.push(SidebarButton::new(Image::new(include_image!("assets/icons/notebook-pen.svg")),"Strategy Planning", || println!("field")));
            sidebar_buttons.push(SidebarButton::new(Image::new(include_image!("assets/icons/database-search.svg")), "Scouting Data", || println!("Scouting data")));
            sidebar_buttons.push(SidebarButton::new(Image::new(include_image!("assets/icons/chart.svg")), "Blue Alliance Data", || println!("Blue alliance")));
            let mut sidetab = Sidebar::new(sidebar_buttons);
            sidetab.show(ui);

            ui.add(&mut self.paint);
        });
    }
}
