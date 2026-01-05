/// Geographic coordinates for a point
#[derive(Debug, Clone, Copy)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
}

impl GeoPoint {
    pub fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }
}

/// Bounding box for a geographic region
#[derive(Debug, Clone, Copy)]
pub struct GeoBounds {
    pub min_lat: f64,
    pub max_lat: f64,
    pub min_lon: f64,
    pub max_lon: f64,
}

impl GeoBounds {
    pub fn new(min_lat: f64, max_lat: f64, min_lon: f64, max_lon: f64) -> Self {
        Self {
            min_lat,
            max_lat,
            min_lon,
            max_lon,
        }
    }

    pub fn center(&self) -> GeoPoint {
        GeoPoint {
            lat: (self.min_lat + self.max_lat) / 2.0,
            lon: (self.min_lon + self.max_lon) / 2.0,
        }
    }

    pub fn width(&self) -> f64 {
        self.max_lon - self.min_lon
    }

    pub fn height(&self) -> f64 {
        self.max_lat - self.min_lat
    }

    /// Expand bounds to include a point
    pub fn expand(&mut self, point: &GeoPoint) {
        self.min_lat = self.min_lat.min(point.lat);
        self.max_lat = self.max_lat.max(point.lat);
        self.min_lon = self.min_lon.min(point.lon);
        self.max_lon = self.max_lon.max(point.lon);
    }
}

impl Default for GeoBounds {
    fn default() -> Self {
        Self {
            min_lat: f64::MAX,
            max_lat: f64::MIN,
            min_lon: f64::MAX,
            max_lon: f64::MIN,
        }
    }
}

/// Continent classification for countries
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Continent {
    Africa,
    Asia,
    Europe,
    NorthAmerica,
    SouthAmerica,
    Oceania,
    Antarctica,
}

impl Continent {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Africa" => Some(Continent::Africa),
            "Asia" => Some(Continent::Asia),
            "Europe" => Some(Continent::Europe),
            "North America" => Some(Continent::NorthAmerica),
            "South America" => Some(Continent::SouthAmerica),
            "Oceania" | "Australia" => Some(Continent::Oceania),
            "Antarctica" => Some(Continent::Antarctica),
            _ => None,
        }
    }

    /// Get neighboring continents for generating plausible wrong answers
    pub fn neighbors(&self) -> &'static [Continent] {
        match self {
            Continent::Africa => &[Continent::Europe, Continent::Asia],
            Continent::Asia => &[Continent::Europe, Continent::Africa, Continent::Oceania],
            Continent::Europe => &[Continent::Asia, Continent::Africa],
            Continent::NorthAmerica => &[Continent::SouthAmerica],
            Continent::SouthAmerica => &[Continent::NorthAmerica],
            Continent::Oceania => &[Continent::Asia],
            Continent::Antarctica => &[],
        }
    }
}

/// A polygon representing part of a country's boundary
/// Countries may have multiple polygons (islands, exclaves)
#[derive(Debug, Clone)]
pub struct GeoPolygon {
    /// Exterior ring coordinates (lon, lat pairs)
    pub exterior: Vec<(f64, f64)>,
}

impl GeoPolygon {
    pub fn new(exterior: Vec<(f64, f64)>) -> Self {
        Self { exterior }
    }
}

/// A single country's data
#[derive(Debug, Clone)]
pub struct Country {
    /// ISO 3166-1 alpha-3 code (e.g., "USA", "DEU")
    pub iso_a3: String,
    /// Display name (e.g., "United States of America")
    pub name: String,
    /// Continent/region for generating plausible wrong answers
    pub continent: Continent,
    /// Bounding box for zoom calculation
    pub bounds: GeoBounds,
    /// Centroid for map centering
    pub centroid: GeoPoint,
    /// Polygons representing country boundaries
    pub polygons: Vec<GeoPolygon>,
}

impl Country {
    pub fn new(
        iso_a3: String,
        name: String,
        continent: Continent,
        bounds: GeoBounds,
        centroid: GeoPoint,
        polygons: Vec<GeoPolygon>,
    ) -> Self {
        Self {
            iso_a3,
            name,
            continent,
            bounds,
            centroid,
            polygons,
        }
    }
}
