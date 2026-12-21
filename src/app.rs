use crate::error::WeatherResult;
use eframe::egui;

#[derive(Default)]
struct WeatherApp {
    city_input: String,
}

impl eframe::App for WeatherApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Welcome to weather dashboard");

            ui.horizontal(|ui| {
                ui.label("Type the city name:");

                ui.text_edit_singleline(&mut self.city_input);
            });

            ui.label(format!("You entered: {}", self.city_input));
        });
    }
}

pub fn run() -> WeatherResult<()> {
    eframe::run_native(
        "Weather Dashboard",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::<WeatherApp>::default())),
    )?;

    Ok(())
}
