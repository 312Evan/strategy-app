mod app;
mod elements;
mod pages;

fn main() {
    let app_name = "2068 Strategy";

    let native_options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        app_name,
        native_options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            cc.egui_ctx.global_style_mut(|style| {
                style.interaction.tooltip_delay = 0.0;
                style.interaction.show_tooltips_only_when_still = false;
            });

            Ok(Box::new(app::App::new(cc)))
        }),
    );
}
