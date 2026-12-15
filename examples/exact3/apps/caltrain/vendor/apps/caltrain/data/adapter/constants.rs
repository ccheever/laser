/// One station on the corridor.
#[derive(Debug, Clone, PartialEq)]
pub struct Station {
    /// Short id.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Fare zone.
    pub zone: u8,
    /// Latitude.
    pub lat: f64,
    /// Longitude.
    pub lon: f64,
    /// Minutes from San Francisco on a local, for schedule generation.
    pub offset_min: f64,
}

/// The corridor, north to south (a slice; the real one has ~31).
pub const STATIONS: &[Station] = &[
    Station {
        id: "sf",
        name: "San Francisco",
        zone: 1,
        lat: 37.7765,
        lon: -122.3947,
        offset_min: 0.0,
    },
    Station {
        id: "22nd",
        name: "22nd Street",
        zone: 1,
        lat: 37.7573,
        lon: -122.3920,
        offset_min: 5.0,
    },
    Station {
        id: "millbrae",
        name: "Millbrae",
        zone: 2,
        lat: 37.6003,
        lon: -122.3868,
        offset_min: 20.0,
    },
    Station {
        id: "sanmateo",
        name: "San Mateo",
        zone: 2,
        lat: 37.5680,
        lon: -122.3240,
        offset_min: 27.0,
    },
    Station {
        id: "redwood",
        name: "Redwood City",
        zone: 3,
        lat: 37.4855,
        lon: -122.2310,
        offset_min: 38.0,
    },
    Station {
        id: "paloalto",
        name: "Palo Alto",
        zone: 3,
        lat: 37.4436,
        lon: -122.1647,
        offset_min: 45.0,
    },
    Station {
        id: "mv",
        name: "Mountain View",
        zone: 4,
        lat: 37.3947,
        lon: -122.0763,
        offset_min: 52.0,
    },
    Station {
        id: "sunnyvale",
        name: "Sunnyvale",
        zone: 4,
        lat: 37.3784,
        lon: -122.0312,
        offset_min: 57.0,
    },
    Station {
        id: "sj",
        name: "San Jose Diridon",
        zone: 4,
        lat: 37.3297,
        lon: -121.9023,
        offset_min: 70.0,
    },
];

/// The fixed day departures are placed on: 2026-08-28 00:00 UTC, in ms.
pub const DAY_START_MS: f64 = 1_787_875_200_000.0;

/// The seeded location when the host has none: Mountain View's platform.
pub const DEFAULT_LOCATION: (f64, f64) = (37.3947, -122.0763);
