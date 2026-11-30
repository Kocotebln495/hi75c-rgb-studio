mod device;
mod model;
mod project_io;
mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1500.0, 1050.0])
            .with_min_inner_size([1180.0, 850.0]),
        ..Default::default()
    };
    eframe::run_native(
        "HI75C RGB Studio",
        options,
        Box::new(|cc| Ok(Box::new(ui::StudioApp::new(cc)))),
    )
}
