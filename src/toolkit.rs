// SPDX-License-Identifier: MPL-2.0

//! The toolkit settings (`com.system76.CosmicTk`) the daemon reads.

use cosmic_config::{CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry};

pub const ID: &str = "com.system76.CosmicTk";

#[derive(Clone, CosmicConfigEntry, Debug, Eq, PartialEq)]
#[version = 1]
pub struct CosmicTk {
    /// Apply the theme to other toolkits.
    pub apply_theme_global: bool,
    /// Show a minimize button in window headers.
    pub show_minimize: bool,
    /// Show a maximize button in window headers.
    pub show_maximize: bool,
}

impl Default for CosmicTk {
    fn default() -> Self {
        CosmicTk {
            apply_theme_global: false,
            show_minimize: true,
            show_maximize: true,
        }
    }
}

impl CosmicTk {
    pub fn config() -> Result<cosmic_config::Config, cosmic_config::Error> {
        cosmic_config::Config::new(ID, Self::VERSION)
    }
}
