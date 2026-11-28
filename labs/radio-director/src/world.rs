//! Wasteland World Simulation (`WorldState`) for NULLFUNK NF-01.
//!
//! Tracks the post-collapse day counter, time of day, weather, geomagnetic Solar Kp index,
//! and solar trickle-charge battery level — organically modulating the radio DSP floor.

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    Dawn,
    AshDay,
    Dusk,
    Midnight,
}

impl TimeOfDay {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dawn => "Dawn",
            Self::AshDay => "AshDay",
            Self::Dusk => "Dusk",
            Self::Midnight => "Midnight",
        }
    }

    pub fn from_hour(hour: u8) -> Self {
        match hour % 24 {
            5..=8 => Self::Dawn,
            9..=16 => Self::AshDay,
            17..=20 => Self::Dusk,
            _ => Self::Midnight,
        }
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weather {
    Clear,
    AshRain,
    DustWind,
    IonosphereStorm,
}

impl Weather {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clear => "Clear",
            Self::AshRain => "AshRain",
            Self::DustWind => "DustWind",
            Self::IonosphereStorm => "IonosphereStorm",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "clear" => Some(Self::Clear),
            "ashrain" | "ash-rain" | "rain" => Some(Self::AshRain),
            "dustwind" | "dust-wind" | "dust" | "wind" => Some(Self::DustWind),
            "ionospherestorm" | "ionosphere-storm" | "storm" => Some(Self::IonosphereStorm),
            _ => None,
        }
    }
}

impl fmt::Display for Weather {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldState {
    pub time_of_day: TimeOfDay,
    pub weather: Weather,
    /// Geomagnetic interference index (0..=9).
    pub solar_kp: u8,
    /// Solar trickle-charge battery percentage (15..=100).
    pub battery_pct: u8,
    /// Days since the airwaves died (e.g. 1482).
    pub day_count: u32,
    /// Current simulated hour (0..=23).
    pub hour: u8,
    /// Current simulated minute (0..=59).
    pub minute: u8,
    /// Deterministic simulation tick counter.
    pub tick: u64,
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            time_of_day: TimeOfDay::Midnight,
            weather: Weather::AshRain,
            solar_kp: 4,
            battery_pct: 74,
            day_count: 1482,
            hour: 2,
            minute: 40,
            tick: 0,
        }
    }
}

impl WorldState {
    #[allow(dead_code)]
    pub fn new(
        day_count: u32,
        hour: u8,
        minute: u8,
        weather: Weather,
        solar_kp: u8,
        battery_pct: u8,
    ) -> Self {
        let hour = hour % 24;
        let minute = minute % 60;
        Self {
            time_of_day: TimeOfDay::from_hour(hour),
            weather,
            solar_kp: solar_kp.min(9),
            battery_pct: battery_pct.clamp(15, 100),
            day_count,
            hour,
            minute,
            tick: 0,
        }
    }

    /// Deterministically advance the wasteland clock by 40 minutes, evolving time of day,
    /// weather patterns, geomagnetic Solar Kp, and solar battery charge.
    pub fn advance_tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);

        let total_minutes = u16::from(self.hour) * 60 + u16::from(self.minute) + 40;
        if total_minutes >= 24 * 60 {
            self.day_count = self.day_count.saturating_add(1);
        }
        let wrapped = total_minutes % (24 * 60);
        self.hour = (wrapped / 60) as u8;
        self.minute = (wrapped % 60) as u8;
        self.time_of_day = TimeOfDay::from_hour(self.hour);

        // Deterministic weather cycle every 4 ticks using a simple LCG mix.
        if self.tick.is_multiple_of(4) {
            let hash = self
                .tick
                .wrapping_mul(6364136223846793005)
                .wrapping_add(u64::from(self.day_count));
            self.weather = match (hash >> 16) % 8 {
                0..=2 => Weather::Clear,
                3 | 4 => Weather::AshRain,
                5 | 6 => Weather::DustWind,
                _ => Weather::IonosphereStorm,
            };
        }

        // Geomagnetic Solar Kp drifts smoothly (0..=9), spiking during IonosphereStorm.
        let kp_wave = ((self.tick.wrapping_mul(7) + u64::from(self.hour)) % 5) as u8;
        self.solar_kp = match self.weather {
            Weather::IonosphereStorm => (6 + (kp_wave % 4)).min(9),
            Weather::DustWind => (3 + kp_wave).min(7),
            Weather::AshRain => (2 + (kp_wave % 4)).min(6),
            Weather::Clear => (1 + (kp_wave % 3)).min(4),
        };

        // Solar trickle charge during daylight; gentle drain at dusk/midnight.
        let delta: i16 = match (self.time_of_day, self.weather) {
            (TimeOfDay::AshDay, Weather::Clear) => 5,
            (TimeOfDay::AshDay, Weather::DustWind) => 2,
            (TimeOfDay::AshDay, _) => 1,
            (TimeOfDay::Dawn, Weather::Clear) => 2,
            (TimeOfDay::Dawn, _) => 0,
            (TimeOfDay::Dusk, _) => -1,
            (TimeOfDay::Midnight, Weather::IonosphereStorm) => -3,
            (TimeOfDay::Midnight, _) => -2,
        };
        let next_batt = (i16::from(self.battery_pct) + delta).clamp(15, 100) as u8;
        self.battery_pct = next_batt;
    }

    /// Compact atmospheric status tag, e.g. `"02:40 Midnight | AshRain | Solar Kp=6"`.
    pub fn summary_tag(&self) -> String {
        format!(
            "{:02}:{:02} {} | {} | Solar Kp={}",
            self.hour, self.minute, self.time_of_day, self.weather, self.solar_kp
        )
    }

    /// Compute organic wasteland DSP modulation:
    /// returns `(rain_level, night_level, static_floor, tape_creep)`, each strictly in `0.0..=1.0`.
    pub fn dsp_modulation(&self) -> (f32, f32, f32, f32) {
        let rain_level: f32 = match self.weather {
            Weather::AshRain => 0.65,
            Weather::IonosphereStorm => 0.42,
            Weather::DustWind => 0.12,
            Weather::Clear => 0.0,
        };

        let night_level: f32 = match self.time_of_day {
            TimeOfDay::Midnight => 0.72,
            TimeOfDay::Dusk => 0.40,
            TimeOfDay::Dawn => 0.24,
            TimeOfDay::AshDay => 0.06,
        };

        let weather_static: f32 = match self.weather {
            Weather::IonosphereStorm => 0.34,
            Weather::DustWind => 0.16,
            Weather::AshRain => 0.10,
            Weather::Clear => 0.04,
        };
        let kp_static = (f32::from(self.solar_kp.min(9)) / 9.0) * 0.48;
        let static_floor = (weather_static + kp_static).clamp(0.0, 1.0);

        // Low battery introduces subtle motor sag / tape wear creep.
        let batt_deficit = ((50.0 - f32::from(self.battery_pct.min(50))) / 35.0).clamp(0.0, 1.0);
        let weather_creep: f32 = match self.weather {
            Weather::DustWind => 0.18,
            Weather::AshRain => 0.12,
            Weather::IonosphereStorm => 0.15,
            Weather::Clear => 0.04,
        };
        let tape_creep = (weather_creep + batt_deficit * 0.35).clamp(0.0, 1.0);

        (
            rain_level.clamp(0.0, 1.0),
            night_level.clamp(0.0, 1.0),
            static_floor,
            tape_creep,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_state_cycles_cleanly_and_bounds_dsp_modulation() {
        let mut world = WorldState::new(1482, 23, 40, Weather::Clear, 2, 20);
        assert_eq!(world.time_of_day, TimeOfDay::Midnight);

        let mut saw_dawn = false;
        let mut saw_day = false;
        let mut saw_dusk = false;
        let mut saw_midnight = false;

        for _ in 0..48 {
            world.advance_tick();
            assert!(world.solar_kp <= 9);
            assert!((15..=100).contains(&world.battery_pct));
            assert!(world.hour < 24);
            assert!(world.minute < 60);

            match world.time_of_day {
                TimeOfDay::Dawn => saw_dawn = true,
                TimeOfDay::AshDay => saw_day = true,
                TimeOfDay::Dusk => saw_dusk = true,
                TimeOfDay::Midnight => saw_midnight = true,
            }

            let (rain, night, static_floor, tape_creep) = world.dsp_modulation();
            for val in [rain, night, static_floor, tape_creep] {
                assert!(val.is_finite());
                assert!((0.0..=1.0).contains(&val), "out of bounds: {val}");
            }
        }

        assert!(world.day_count > 1482);
        assert!(saw_dawn && saw_day && saw_dusk && saw_midnight);
    }

    #[test]
    fn summary_tag_formats_expected_fields() {
        let world = WorldState::new(1482, 2, 40, Weather::AshRain, 6, 70);
        assert_eq!(world.summary_tag(), "02:40 Midnight | AshRain | Solar Kp=6");
    }
}
