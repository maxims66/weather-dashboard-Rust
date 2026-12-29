use crate::{aqi, error, models, state, storage, weather_code, worker};
use std::{path, sync::mpsc};

fn load_favorites(
    path: path::PathBuf,
) -> (storage::Favorites, Option<path::PathBuf>, Option<String>) {
    match storage::load(&path) {
        Ok(favorites) => (favorites, Some(path), None),
        Err(err) => (
            storage::Favorites::default(),
            None,
            Some(format!("{err}\nChanges to favorites will not be saved.")),
        ),
    }
}

enum Action {
    Search(String),
    Select(models::Location),
    AddFavorite(models::Location),
    RemoveFavorite(models::Location),
}

struct WeatherApp {
    city_input: String,
    search_location: String,
    state: state::AppState,
    requests: mpsc::Sender<worker::Request>,
    responses: mpsc::Receiver<worker::Response>,
    favorites: storage::Favorites,
    storage_path: Option<path::PathBuf>,
    storage_message: Option<String>,
}

impl WeatherApp {
    fn try_new(cc: &eframe::CreationContext) -> error::WeatherResult<Self> {
        let (requests, responses) = worker::spawn_worker(cc.egui_ctx.clone())?;

        let (favorites, storage_path, storage_message) = match storage::default_path() {
            Ok(path) => load_favorites(path),
            Err(err) => (
                storage::Favorites::default(),
                None,
                Some(format!("{err}\nChanges to favorites will not be saved.")),
            ),
        };

        Ok(Self {
            city_input: String::new(),
            search_location: String::new(),
            state: state::AppState::default(),
            requests,
            responses,
            favorites,
            storage_path,
            storage_message,
        })
    }

    fn send_request(&mut self, request: worker::Request) {
        if let Err(err) = self.requests.send(request) {
            eprintln!(
                "An error occurred during sending a message to worker: {}",
                err
            );
            self.state.worker_stopped();
        }
    }
    fn save_favorites(&mut self) {
        if let Some(path) = &self.storage_path {
            match storage::save(path, &self.favorites) {
                Err(err) => {
                    self.storage_message = Some(err.to_string());
                }
                Ok(_) => {
                    self.storage_message = None;
                }
            }
        };
    }
}

impl eframe::App for WeatherApp {
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
        loop {
            let response = self.responses.try_recv();
            match response {
                Ok(response) => {
                    self.state.apply(response);
                }
                Err(err) => {
                    if matches!(err, mpsc::TryRecvError::Disconnected) {
                        self.state.worker_stopped();
                    }
                    break;
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut action: Option<Action> = None;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Welcome to weather dashboard");

            ui.horizontal(|ui| {
                ui.label("Type the city name:");

                let response = ui.text_edit_singleline(&mut self.city_input);
                let enter_pressed =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("Search").clicked() || enter_pressed {
                    action = Some(Action::Search(self.city_input.clone()));
                }

                if ui.button("Clear").clicked() {
                    self.city_input.clear();
                }
            });

            ui.separator();

            match &self.state.search {
                state::Load::Ready(items) => {
                    if items.is_empty() {
                        ui.label("No locations found");
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt("search_location_scroll")
                            .show(ui, |ui| {
                                for (index, item) in items.iter().enumerate() {
                                    let text_item =
                                        format!("{}. {}, {}", index + 1, item.name, item.country);

                                    if ui.selectable_label(false, &text_item).clicked() {
                                        action = Some(Action::Select(item.clone()));
                                        self.search_location =
                                            format!("{}({})", item.name, item.country);
                                    }
                                }
                            });
                    }
                }
                state::Load::Loading => {
                    let text = format!("Looking for {}", self.city_input);
                    ui.label(text);
                }
                state::Load::Failed(err) => {
                    let text = format!("Search failed: {err}");
                    ui.label(text);
                }
                state::Load::Idle => {}
            }

            match &self.state.report {
                state::Load::Ready(report) => {
                    if !self.favorites.contains(report.location.id)
                        && ui.button("Add to favorites").clicked()
                    {
                        action = Some(Action::AddFavorite(report.location.clone()));
                    }

                    let location_text = format!(
                        "Forecast for {}({})",
                        report.location.name, report.location.country
                    );
                    ui.label(location_text);

                    if let Some(code) = report.forecast.current_weather.weather_code {
                        let weather_condition = weather_code::WeatherCondition::from_code(code);
                        let text = format!(
                            "{} {}",
                            weather_condition.description(),
                            weather_condition.icon()
                        );
                        ui.label(text);
                    }

                    if let Some(aqi) = &report.air_quality
                        && let Some(index) = aqi.european_aqi
                    {
                        let aqi_category = aqi::AqiCategory::from_index(index);
                        let text = format!("{}: {}", aqi_category.label(), aqi_category.advice());
                        ui.label(text);
                    }

                    let forecast_text = format!("{:?}", report.forecast);
                    ui.label(forecast_text);

                    let air_quality_text = if let Some(ref air_quality) = report.air_quality {
                        format!("{:?}", air_quality)
                    } else {
                        String::from("No air quality data")
                    };
                    ui.label(air_quality_text);
                }
                state::Load::Loading => {
                    let text = format!("Request weather forecast for {}", self.search_location);
                    ui.label(text);
                }
                state::Load::Failed(err) => {
                    let text = format!("Forecast request failed: {}", err);
                    ui.label(text);
                }
                state::Load::Idle => {}
            }

            ui.separator();
            ui.label("Favorites: ");

            if let Some(ref text) = self.storage_message {
                ui.label(text);
            }

            let favorites = self.favorites.locations();
            if favorites.is_empty() {
                let text = "You don’t have any locations saved to your favorites yet";
                ui.label(text);
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("favorites_scroll")
                    .show(ui, |ui| {
                        for location in favorites {
                            let favorite_text = format!("{}, {}", location.name, location.country);
                            ui.horizontal(|ui| {
                                if ui.selectable_label(false, favorite_text).clicked() {
                                    action = Some(Action::Select(location.clone()));
                                    self.search_location =
                                        format!("{}({})", location.name, location.country);
                                }
                                if ui.button("Remove").clicked() {
                                    action = Some(Action::RemoveFavorite(location.clone()));
                                }
                            });
                        }
                    });
            }
        });

        if let Some(action) = action.take() {
            match action {
                Action::Search(query) => {
                    let request = self.state.begin_search(query);
                    self.send_request(request);
                    self.state.clear_report();
                }
                Action::Select(location) => {
                    let request = self.state.begin_report(location);
                    self.send_request(request);
                    self.state.clear_search();
                }
                Action::AddFavorite(location) => {
                    self.favorites.add(location);
                    self.save_favorites();
                }
                Action::RemoveFavorite(location) => {
                    self.favorites.remove(location.id);
                    self.save_favorites();
                }
            }
        }
    }
}

pub fn run() -> error::WeatherResult<()> {
    eframe::run_native(
        "Weather Dashboard",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(WeatherApp::try_new(cc)?))),
    )?;

    Ok(())
}
