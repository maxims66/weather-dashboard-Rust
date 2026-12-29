use crate::{models, worker};

#[derive(Debug, Default, PartialEq)]
pub enum Load<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(String),
}

#[derive(Default)]
pub struct AppState {
    pub search: Load<Vec<models::Location>>,
    latest_search: u32,
    pub report: Load<models::WeatherReport>,
    latest_report: u32,
}

impl AppState {
    pub fn begin_search(&mut self, query: String) -> worker::Request {
        self.latest_search = self.latest_search.wrapping_add(1);
        self.search = Load::Loading;
        worker::Request::Search {
            id: self.latest_search,
            query,
        }
    }

    pub fn begin_report(&mut self, location: models::Location) -> worker::Request {
        self.latest_report = self.latest_report.wrapping_add(1);
        self.report = Load::Loading;
        worker::Request::Report {
            id: self.latest_report,
            location,
        }
    }

    pub fn apply(&mut self, response: worker::Response) {
        match response {
            worker::Response::Search { id, result } if id == self.latest_search => {
                self.search = match result {
                    Ok(locations) => Load::Ready(locations),
                    Err(err) => Load::Failed(err),
                };
            }
            worker::Response::Report { id, result } if id == self.latest_report => {
                self.report = match *result {
                    Ok(report) => Load::Ready(report),
                    Err(err) => Load::Failed(err),
                };
            }
            _ => {}
        }
    }

    pub fn clear_search(&mut self) {
        self.latest_search = self.latest_search.wrapping_add(1);
        self.search = Load::Idle;
    }

    pub fn clear_report(&mut self) {
        self.latest_report = self.latest_report.wrapping_add(1);
        self.report = Load::Idle;
    }

    pub fn worker_stopped(&mut self) {
        if self.search == Load::Loading {
            let search_message = String::from(
                "Background worker stopped. Please restart the app. Cannot process any request for locations search",
            );

            self.search = Load::Failed(search_message);
        }

        if self.report == Load::Loading {
            let report_message = String::from(
                "Background worker stopped. Please restart the app. Cannot process any request for forecast and air quality info",
            );

            self.report = Load::Failed(report_message);
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    fn get_loading_search_app() -> Result<(AppState, worker::Request), Box<dyn std::error::Error>> {
        let location = String::from("Moscow");

        let mut app = AppState::default();
        let request = app.begin_search(location);
        assert_eq!(app.search, Load::Loading);
        Ok((app, request))
    }

    fn sample_location(name: &str) -> models::Location {
        models::Location {
            id: 1122,
            name: String::from(name),
            country: String::from("Not important"),
            latitude: 50f64,
            longitude: 50f64,
            timezone: String::from("Not important"),
            population: None,
        }
    }

    #[test]
    fn check_begin_search() -> Result<(), Box<dyn std::error::Error>> {
        let (app, request) = get_loading_search_app()?;

        assert!(matches!(app.search, Load::Loading));

        let worker::Request::Search { query, .. } = request else {
            return Err("Should be deconstructed".into());
        };
        assert_eq!(query, String::from("Moscow"));
        Ok(())
    }

    #[test]
    fn check_current_response_becomes_ready() -> Result<(), Box<dyn std::error::Error>> {
        let query = String::from("Moscow");
        let (mut app, _) = get_loading_search_app()?;

        let locations = vec![sample_location(&query)];
        let response = worker::Response::Search {
            id: app.latest_search,
            result: Ok(locations.clone()),
        };

        app.apply(response);
        assert_eq!(app.search, Load::Ready(locations));
        Ok(())
    }

    #[test]
    fn check_error_becomes_failed() -> Result<(), Box<dyn std::error::Error>> {
        let (mut app, _) = get_loading_search_app()?;

        let error_message = String::from("Random check message");
        let response = worker::Response::Search {
            id: app.latest_search,
            result: Err(error_message.clone()),
        };

        app.apply(response);

        assert_eq!(app.search, Load::Failed(error_message));
        Ok(())
    }

    #[test]
    fn check_stale_search_response_is_ignored() -> Result<(), Box<dyn std::error::Error>> {
        let (mut app, _) = get_loading_search_app()?;
        let stale_id = app.latest_search;

        let _ = app.begin_search(String::from("Chisinau"));

        let stale_response = worker::Response::Search {
            id: stale_id,
            result: Ok(vec![sample_location("Moscow")]),
        };

        app.apply(stale_response);
        assert_eq!(app.search, Load::Loading);
        Ok(())
    }

    #[test]
    fn check_stale_report_response_is_ignored() -> Result<(), Box<dyn std::error::Error>> {
        let mut app = AppState::default();
        let _ = app.begin_report(sample_location("Moscow"));
        let stale_id = app.latest_report;

        let _ = app.begin_report(sample_location("Chisinau"));

        let stale_response = worker::Response::Report {
            id: stale_id,
            result: Box::new(Err(String::from("Stale report error"))),
        };

        app.apply(stale_response);
        assert_eq!(app.report, Load::Loading);
        Ok(())
    }

    #[test]
    fn check_search_does_not_change_report_state() -> Result<(), Box<dyn std::error::Error>> {
        let mut app = AppState::default();
        let report_error = String::from("Report failed earlier");
        app.report = Load::Failed(report_error.clone());
        let latest_report_id = app.latest_report;

        let _ = app.begin_search(String::from("Moscow"));
        let search_response = worker::Response::Search {
            id: app.latest_search,
            result: Ok(vec![sample_location("Moscow")]),
        };
        app.apply(search_response);

        assert_eq!(app.report, Load::Failed(report_error));
        assert_eq!(app.latest_report, latest_report_id);
        Ok(())
    }

    #[test]
    fn check_worker_stopped_changes_only_loading() -> Result<(), Box<dyn std::error::Error>> {
        let (mut app, _) = get_loading_search_app()?;
        let ready_locations = vec![sample_location("Moscow")];

        app.worker_stopped();
        assert!(matches!(app.search, Load::Failed(_)));
        assert_eq!(app.report, Load::Idle);

        app.search = Load::Ready(ready_locations.clone());
        let _ = app.begin_report(sample_location("Chisinau"));

        app.worker_stopped();
        assert_eq!(app.search, Load::Ready(ready_locations));
        assert!(matches!(app.report, Load::Failed(_)));
        Ok(())
    }

    #[test]
    fn check_search_after_clear() -> Result<(), Box<dyn std::error::Error>> {
        let (mut app, _) = get_loading_search_app()?;
        assert_eq!(app.search, Load::Loading);
        let old_search_id = app.latest_search;
        app.clear_search();
        assert_eq!(app.search, Load::Idle);

        let location = String::from("New Location");
        let _ = app.begin_search(location);

        assert_ne!(app.latest_search, old_search_id);
        Ok(())
    }
}
