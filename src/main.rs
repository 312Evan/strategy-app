mod app;
mod elements;
mod page;

fn main() {
    let app_name = "2068 Strategy";

    let native_options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        app_name,
        native_options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app::App::new(cc)))
        }),
    );
}
