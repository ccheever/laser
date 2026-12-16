use crate::k;
use exact_game_host::Level;

fn level(index: u32) -> Level {
    [Level::Nominal, Level::Fair, Level::Serious, Level::Critical][index as usize]
}

pub fn map_memory_trim(trim_level: i32, api_level: u32) -> Level {
    level(k::ga_trim(trim_level, api_level).unwrap())
}
pub fn map_thermal_status(status: i32) -> Level {
    level(k::ga_thermal(status).unwrap())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PressureTracker {
    pub memory: Level,
    pub thermal: Level,
    pub api_level: u32,
}
impl PressureTracker {
    fn from_k(state: k::GaPressure) -> Self {
        Self {
            memory: level(state.memory),
            thermal: level(state.thermal),
            api_level: state.api,
        }
    }
    pub fn new(api_level: u32) -> Self {
        Self::from_k(
            k::ga_pressure(
                k::GaPressure {
                    api: api_level,
                    ..Default::default()
                },
                0,
                0,
            )
            .unwrap(),
        )
    }
    fn apply(&mut self, op: u32, value: i32) -> (Level, Level) {
        let state = k::GaPressure {
            memory: self.memory as u32,
            thermal: self.thermal as u32,
            api: self.api_level,
        };
        *self = Self::from_k(k::ga_pressure(state, op, value).unwrap());
        (self.memory, self.thermal)
    }
    pub fn on_trim(&mut self, trim_level: i32) -> (Level, Level) {
        self.apply(1, trim_level)
    }
    pub fn on_thermal(&mut self, status: i32) -> (Level, Level) {
        self.apply(2, status)
    }
    pub fn on_start(&mut self) -> (Level, Level) {
        self.apply(3, 0)
    }
}
