use crate::{error::WeatherResult, weather_code};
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

            let codes = [
                0,
                1,
                2,
                3,
                45,
                48,
                51,
                53,
                55,
                56,
                57,
                61,
                63,
                65,
                66,
                67,
                71,
                73,
                75,
                77,
                80,
                81,
                82,
                85,
                86,
                95,
                96,
                99,
                u16::MAX,
            ];

            for code in codes {
                ui.horizontal(|ui| {
                    ui.label(weather_code::WeatherCondition::from_code(code).icon());
                    ui.label(weather_code::WeatherCondition::from_code(code).description());
                });
            }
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
