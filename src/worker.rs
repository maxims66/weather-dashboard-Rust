use crate::api::client::WeatherClient;
use crate::{error, models};
use std::sync::mpsc;
use std::thread;

pub enum Request {
    Search { id: u32, query: String },
    Report { id: u32, location: models::Location },
}

pub enum Response {
    Search {
        id: u32,
        result: Result<Vec<models::Location>, String>,
    },
    Report {
        id: u32,
        result: Box<Result<models::WeatherReport, String>>,
    },
}

pub fn spawn_worker(
    ctx: egui::Context,
) -> error::WeatherResult<(mpsc::Sender<Request>, mpsc::Receiver<Response>)> {
    let (request_tx, request_rx) = mpsc::channel::<Request>();
    let (response_tx, response_rx) = mpsc::channel::<Response>();

    thread::Builder::new()
        .name(String::from("weather-worker"))
        .spawn(move || {
            let client = WeatherClient::new();

            while let Ok(request) = request_rx.recv() {
                let response = handle(&client, request);

                if response_tx.send(response).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        })
        .map_err(|reason| error::WeatherError::Thread {
            reason: reason.to_string(),
        })?;

    Ok((request_tx, response_rx))
}

fn handle(client: &WeatherClient, request: Request) -> Response {
    match request {
        Request::Search { id, query } => Response::Search {
            id,
            result: client.search_locations(&query).map_err(|e| e.to_string()),
        },
        Request::Report { id, location } => Response::Report {
            id,
            result: Box::new(client.fetch_report(&location).map_err(|e| e.to_string())),
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::api;

    use super::*;

    #[test]
    fn check_worker_handle() -> Result<(), Box<dyn std::error::Error>> {
        let client = api::client::WeatherClient::new();
        let request = Request::Search {
            id: 1133,
            query: String::new(),
        };

        let response = handle(&client, request);
        assert!(matches!(response, Response::Search { id: 1133, result } if result.is_err()));
        Ok(())
    }
}
