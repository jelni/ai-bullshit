use super::{Deserialize, Serialize};
#[derive(PartialEq, Eq, Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub enum Weather {
    #[default]
    Clear,
    Rain,
    Snow,
    Storm,
    Tornado,
    Sandstorm,
    Earthquake,
    Eclipse,
    Fog,
    Wildfire,
    Inferno,
    Firestorm,
}

/// The sky as the land feels it.
///
/// One value the flora, water, and digger-soil systems all
/// read, whether it came from a
/// mode's fixed `Weather` or from the season engine's rolling
/// front (see `Front::sky`). Before this existed, flora and
/// water read only the mode weather — `Clear` for a whole
/// normal run — so a Rain front could pour for 600 ticks and
/// the board still recorded a drought, Snowfall never froze
/// the water, and a Heatwave never wilted anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sky {
    /// 0 dry, 1 damp (neither floods nor dries), 2 rain,
    /// 3 downpour.
    pub wet: u8,
    /// 0 mild, 2 hot (wilt streaks run, dry spells double),
    /// 3 scorching (diggers rest).
    pub heat: u8,
    /// Surface water skins with ice; currents stop.
    pub freeze: bool,
    /// Flora growth permille at full moisture.
    pub grow: u64,
    /// Flora wither permille.
    pub wither: u64,
}

impl Sky {
    #[must_use]
    pub const fn new(
        wet: u8,
        heat: u8,
        freeze: bool,
        grow: u64,
        wither: u64,
    ) -> Self {
        Self { wet, heat, freeze, grow, wither }
    }

    /// A mode's fixed weather, as the land feels it. The
    /// grow/wither rates are the flora table's originals, so
    /// weather modes play exactly as they did.
    #[must_use]
    pub const fn from_weather(weather: Weather) -> Self {
        match weather {
            Weather::Clear => Self::new(0, 0, false, 34, 2),
            Weather::Rain => Self::new(2, 0, false, 120, 0),
            Weather::Snow => Self::new(1, 0, true, 0, 3),
            Weather::Storm => Self::new(3, 0, false, 140, 6),
            Weather::Tornado => Self::new(0, 0, false, 6, 45),
            Weather::Sandstorm => Self::new(0, 1, false, 3, 70),
            Weather::Earthquake => Self::new(0, 0, false, 12, 35),
            Weather::Eclipse | Weather::Fog => {
                Self::new(1, 0, false, 45, 0)
            },
            Weather::Wildfire
            | Weather::Inferno
            | Weather::Firestorm => Self::new(0, 3, false, 0, 140),
        }
    }

    /// Whether turned soil can sprout under this sky: not
    /// under ice, scorching heat, or a sand-blasting wither.
    #[must_use]
    pub const fn diggers_dormant(self) -> bool {
        self.freeze || self.heat >= 3 || self.wither >= 70
    }
}

impl From<Weather> for Sky {
    fn from(weather: Weather) -> Self {
        Self::from_weather(weather)
    }
}
