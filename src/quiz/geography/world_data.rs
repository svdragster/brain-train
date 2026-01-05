use super::capitals::get_capital;
use super::country::{Continent, Country, GeoBounds, GeoPoint, GeoPolygon};
use geojson::{Feature, GeoJson, Geometry, Value};
use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Embedded GeoJSON data from Natural Earth
const GEOJSON_DATA: &[u8] = include_bytes!("../../../assets/geography/countries.geojson");

/// Container for all world geography data
pub struct WorldData {
    /// All countries indexed by ISO alpha-3 code
    pub countries: HashMap<String, Country>,
    /// Country codes grouped by continent for wrong answer generation
    pub by_continent: HashMap<Continent, Vec<String>>,
    /// List of all country codes for random selection
    pub country_codes: Vec<String>,
}

impl WorldData {
    /// Load from embedded GeoJSON data
    pub fn load() -> Self {
        let geojson_str = std::str::from_utf8(GEOJSON_DATA).expect("Invalid UTF-8 in GeoJSON");
        let geojson: GeoJson = geojson_str.parse().expect("Failed to parse GeoJSON");

        let mut countries = HashMap::new();
        let mut by_continent: HashMap<Continent, Vec<String>> = HashMap::new();

        if let GeoJson::FeatureCollection(collection) = geojson {
            for feature in collection.features {
                if let Some(country) = Self::parse_feature(feature) {
                    let code = country.iso_a3.clone();
                    let continent = country.continent;

                    by_continent
                        .entry(continent)
                        .or_default()
                        .push(code.clone());
                    countries.insert(code, country);
                }
            }
        }

        let country_codes: Vec<String> = countries.keys().cloned().collect();

        Self {
            countries,
            by_continent,
            country_codes,
        }
    }

    fn parse_feature(feature: Feature) -> Option<Country> {
        let props = feature.properties?;
        let geometry = feature.geometry?;

        // Extract properties - prefer ADM0_A3 over ISO_A3 (France has ISO_A3="-99" but ADM0_A3="FRA")
        let iso_a3 = props
            .get("ADM0_A3")
            .and_then(|v| v.as_str())
            .filter(|s| *s != "-99" && !s.is_empty())
            .or_else(|| {
                props
                    .get("ISO_A3")
                    .and_then(|v| v.as_str())
                    .filter(|s| *s != "-99" && !s.is_empty())
            })?
            .to_string();

        let name = props.get("NAME")?.as_str()?.to_string();
        let continent_str = props.get("CONTINENT")?.as_str()?;
        let continent = Continent::from_str(continent_str)?;

        // Parse geometry into polygons
        let (polygons, bounds) = Self::parse_geometry(geometry)?;

        // Calculate centroid from bounds
        let centroid = bounds.center();

        Some(Country::new(
            iso_a3, name, continent, bounds, centroid, polygons,
        ))
    }

    fn parse_geometry(geometry: Geometry) -> Option<(Vec<GeoPolygon>, GeoBounds)> {
        let mut polygons = Vec::new();
        let mut bounds = GeoBounds::default();

        match geometry.value {
            Value::Polygon(rings) => {
                if let Some(exterior) = rings.into_iter().next() {
                    let coords: Vec<(f64, f64)> = exterior
                        .into_iter()
                        .map(|p| {
                            let lon = p[0];
                            let lat = p[1];
                            bounds.expand(&GeoPoint::new(lat, lon));
                            (lon, lat)
                        })
                        .collect();
                    polygons.push(GeoPolygon::new(coords));
                }
            }
            Value::MultiPolygon(multi) => {
                for polygon in multi {
                    if let Some(exterior) = polygon.into_iter().next() {
                        let coords: Vec<(f64, f64)> = exterior
                            .into_iter()
                            .map(|p| {
                                let lon = p[0];
                                let lat = p[1];
                                bounds.expand(&GeoPoint::new(lat, lon));
                                (lon, lat)
                            })
                            .collect();
                        polygons.push(GeoPolygon::new(coords));
                    }
                }
            }
            _ => return None,
        }

        if polygons.is_empty() {
            return None;
        }

        Some((polygons, bounds))
    }

    /// Get a random country
    pub fn random_country(&self) -> Option<&Country> {
        if self.country_codes.is_empty() {
            return None;
        }
        let idx = rand_index(self.country_codes.len());
        self.countries.get(&self.country_codes[idx])
    }

    /// Get plausible wrong answers (countries from same or nearby continents)
    pub fn get_wrong_answers(&self, correct: &Country, count: usize) -> Vec<&Country> {
        let mut candidates: Vec<&Country> = Vec::new();

        // First, get countries from the same continent
        if let Some(codes) = self.by_continent.get(&correct.continent) {
            for code in codes {
                if code != &correct.iso_a3 {
                    if let Some(country) = self.countries.get(code) {
                        candidates.push(country);
                    }
                }
            }
        }

        // If not enough, add from neighboring continents
        if candidates.len() < count {
            for neighbor in correct.continent.neighbors() {
                if let Some(codes) = self.by_continent.get(neighbor) {
                    for code in codes {
                        if let Some(country) = self.countries.get(code) {
                            if !candidates.iter().any(|c| c.iso_a3 == country.iso_a3) {
                                candidates.push(country);
                            }
                        }
                    }
                }
            }
        }

        // Shuffle and take required count
        shuffle_and_take(&candidates, count)
    }

    /// Get total number of countries
    pub fn country_count(&self) -> usize {
        self.countries.len()
    }

    /// Get plausible wrong capital answers (capitals from same or nearby continents)
    pub fn get_wrong_capitals(&self, correct: &Country, count: usize) -> Vec<String> {
        let mut candidates: Vec<String> = Vec::new();
        let correct_capital = get_capital(&correct.iso_a3);

        // First, get capitals from countries on the same continent
        if let Some(codes) = self.by_continent.get(&correct.continent) {
            for code in codes {
                if code != &correct.iso_a3 {
                    if let Some(capital) = get_capital(code) {
                        // Don't include the correct answer
                        if correct_capital != Some(capital) {
                            candidates.push(capital.to_string());
                        }
                    }
                }
            }
        }

        // If not enough, add capitals from neighboring continents
        if candidates.len() < count {
            for neighbor in correct.continent.neighbors() {
                if let Some(codes) = self.by_continent.get(neighbor) {
                    for code in codes {
                        if let Some(capital) = get_capital(code) {
                            if correct_capital != Some(capital)
                                && !candidates.iter().any(|c| c == capital)
                            {
                                candidates.push(capital.to_string());
                            }
                        }
                    }
                }
            }
        }

        // Shuffle and take required count
        shuffle_strings_and_take(&candidates, count)
    }
}

/// Lazy-loaded global instance
pub static WORLD_DATA: LazyLock<WorldData> = LazyLock::new(WorldData::load);

/// Simple random index generator using system time
fn rand_index(max: usize) -> usize {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as usize;
    nanos % max
}

/// Shuffle and take n elements from a slice
fn shuffle_and_take<'a, T>(items: &[&'a T], count: usize) -> Vec<&'a T> {
    if items.is_empty() {
        return Vec::new();
    }

    let mut indices: Vec<usize> = (0..items.len()).collect();
    let len = indices.len();

    // Fisher-Yates shuffle
    for i in (1..len).rev() {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as usize;
        let j = seed % (i + 1);
        indices.swap(i, j);
    }

    indices
        .into_iter()
        .take(count)
        .filter_map(|i| items.get(i).copied())
        .collect()
}

/// Shuffle and take n elements from a vector of strings
fn shuffle_strings_and_take(items: &[String], count: usize) -> Vec<String> {
    if items.is_empty() {
        return Vec::new();
    }

    let mut indices: Vec<usize> = (0..items.len()).collect();
    let len = indices.len();

    // Fisher-Yates shuffle
    for i in (1..len).rev() {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as usize;
        let j = seed % (i + 1);
        indices.swap(i, j);
    }

    indices
        .into_iter()
        .take(count)
        .filter_map(|i| items.get(i).cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_data_loads() {
        let world = WorldData::load();
        println!("Loaded {} countries", world.countries.len());
        assert!(world.countries.len() > 150, "Should have at least 150 countries");
        
        // Check some specific countries exist
        assert!(world.countries.contains_key("USA"), "USA should exist");
        assert!(world.countries.contains_key("DEU"), "Germany should exist");
        assert!(world.countries.contains_key("JPN"), "Japan should exist");
        assert!(world.countries.contains_key("FRA"), "France should exist");
    }

    #[test]
    fn test_random_country() {
        let world = WorldData::load();
        let country = world.random_country();
        assert!(country.is_some(), "Should get a random country");
    }

    #[test]
    fn test_wrong_answers() {
        let world = WorldData::load();
        if let Some(country) = world.countries.get("USA") {
            let wrong = world.get_wrong_answers(country, 5);
            assert_eq!(wrong.len(), 5, "Should get 5 wrong answers");
            for w in &wrong {
                assert_ne!(w.iso_a3, "USA", "Wrong answers should not include correct");
            }
        }
    }
}
