use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wallpaper {
    #[default]
    Aurora,
    Midnight,
    Dune,
}

impl Wallpaper {
    pub const ALL: [Self; 3] = [Self::Aurora, Self::Midnight, Self::Dune];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Aurora => "aurora",
            Self::Midnight => "midnight",
            Self::Dune => "dune",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Aurora => "Aurora",
            Self::Midnight => "Midnight",
            Self::Dune => "Dune",
        }
    }

    pub fn file_name(self) -> &'static str {
        match self {
            Self::Aurora => "aurora.svg",
            Self::Midnight => "midnight.svg",
            Self::Dune => "dune.svg",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|wallpaper| wallpaper.slug() == slug)
    }
}
