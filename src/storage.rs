use crate::error;
use crate::models;
use directories::ProjectDirs;
use std::{fs, io::ErrorKind, path::Path};

#[derive(Debug, Default, PartialEq)]
pub struct Favorites {
    locations: Vec<models::Location>,
}

impl Favorites {
    pub fn contains(&self, id: u32) -> bool {
        self.locations.iter().any(|m| m.id == id)
    }

    /// Returns false if the location was already in the list
    pub fn add(&mut self, location: models::Location) -> bool {
        if self.contains(location.id) {
            return false;
        }
        self.locations.push(location);
        true
    }

    /// Returns false if the location was not in the list
    pub fn remove(&mut self, id: u32) -> bool {
        let before = self.locations.len();
        self.locations.retain(|m| m.id != id);
        self.locations.len() != before
    }

    pub fn locations(&self) -> &[models::Location] {
        &self.locations
    }
}

pub fn default_path() -> error::WeatherResult<std::path::PathBuf> {
    let Some(dirs) = ProjectDirs::from("", "mxs", "weather_dashboard") else {
        return Err(error::WeatherError::NoDataDirectory);
    };

    Ok(dirs.data_dir().join("favorites.json"))
}

pub fn load(path: &Path) -> error::WeatherResult<Favorites> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Favorites::default()),
        Err(e) => return Err(e.into()),
    };

    let result: Vec<models::Location> = serde_json::from_str(&text)?;
    let mut favorites = Favorites::default();
    result.into_iter().for_each(|location| {
        favorites.add(location);
    });
    Ok(favorites)
}

pub fn save(path: &Path, favorites: &Favorites) -> error::WeatherResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let text = serde_json::to_string_pretty(favorites.locations())?;
    let temporary = path.with_extension("json.temp");

    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    fn location_new(name: &str, id: u32) -> models::Location {
        models::Location {
            id,
            name: String::from(name),
            country: String::from("Not important for tests"),
            latitude: 50f64,
            longitude: 60f64,
            timezone: String::from("Not important for tests"),
            population: None,
        }
    }

    fn get_file_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir()
            .join(format!("weather_test_{}", std::process::id()))
            .join(name)
    }

    fn write_file(path: &Path, text: &str) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(path, text)?;
        Ok(())
    }

    #[test]
    fn check_add_twice() -> Result<(), Box<dyn std::error::Error>> {
        let mut favorites = Favorites::default();

        let location = location_new("Moscow", 1122);

        let mut response = favorites.add(location.clone());
        assert!(response);

        response = favorites.add(location);
        assert!(!response);
        assert_eq!(favorites.locations.len(), 1);
        Ok(())
    }

    #[test]
    fn check_remove_twice() -> Result<(), Box<dyn std::error::Error>> {
        let id = 1122;
        let location = location_new("Moscow", id);

        let mut favorites = Favorites {
            locations: vec![location],
        };

        let mut response = favorites.remove(id);
        assert!(response);

        response = favorites.remove(id);
        assert!(!response);
        assert!(favorites.locations.is_empty());
        Ok(())
    }

    #[test]
    fn check_add_twice_with_same_name() -> Result<(), Box<dyn std::error::Error>> {
        let mut favorites = Favorites::default();

        let name = "Moscow";
        let id = 1122;
        let location_1 = location_new(name, id);
        let location_2 = location_new(name, id + 1);

        let mut response = favorites.add(location_1);
        assert!(response);

        response = favorites.add(location_2);
        assert!(response);
        assert_eq!(favorites.locations.len(), 2);
        Ok(())
    }

    #[test]
    fn check_load_inexistent_file() -> Result<(), Box<dyn std::error::Error>> {
        let path = get_file_path("inexistent.json");

        let response = load(&path)?;

        assert!(response.locations().is_empty());
        Ok(())
    }

    #[test]
    fn check_load_after_save() -> Result<(), Box<dyn std::error::Error>> {
        let path = get_file_path("load_after_save_file.json");

        let mut favorites = Favorites::default();
        let location = location_new("Chișinău", 1122);
        let response = favorites.add(location);

        assert!(response);

        save(&path, &favorites)?;

        let response = load(&path)?;

        assert_eq!(response, favorites);
        Ok(())
    }

    #[test]
    fn err_load_invalid_json() -> Result<(), Box<dyn std::error::Error>> {
        let path = get_file_path("invalid_json_file.json");
        let text = "Not a JSON text";
        write_file(&path, text)?;

        let response = load(&path);

        assert!(matches!(response, Err(error::WeatherError::Json(..))));
        Ok(())
    }

    #[test]
    fn check_load_duplicates() -> Result<(), Box<dyn std::error::Error>> {
        let path = get_file_path("duplicates.json");
        let location = location_new("Chișinău", 1122);
        let text = serde_json::to_string_pretty(&vec![location.clone(), location.clone()])?;
        write_file(&path, &text)?;

        let response = load(&path)?;

        assert_eq!(response.locations().len(), 1);
        assert_eq!(
            response,
            Favorites {
                locations: vec![location]
            }
        );
        Ok(())
    }

    #[test]
    fn check_save_overwrites_existing_file() -> Result<(), Box<dyn std::error::Error>> {
        let path = get_file_path("overwrite.json");

        let old_location = location_new("Moscow", 1122);
        let old_favorites = Favorites {
            locations: vec![old_location],
        };
        save(&path, &old_favorites)?;

        let new_location = location_new("Chișinău", 3344);
        let new_favorites = Favorites {
            locations: vec![new_location.clone()],
        };
        save(&path, &new_favorites)?;

        let response = load(&path)?;

        assert_eq!(
            response,
            Favorites {
                locations: vec![new_location]
            }
        );
        Ok(())
    }
}
