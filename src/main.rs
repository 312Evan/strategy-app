use eframe::egui;

fn main() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("app name", native_options, Box::new(|cc| Ok(Box::new(app::new(cc)))));
}

#[derive(Default)]
struct app {}

impl app {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for app{
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
       egui::CentralPanel::default().show(ui, |ui| {
           ui.heading("Hello World!");
           ui.label("this is a label");
       });
   }
}