//! Theme Management Module
//!
//! Handles application themes and styling.

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Theme definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub dark_mode: bool,
    pub primary_color: [u8; 3],
    pub secondary_color: [u8; 3],
    pub background_color: [u8; 3],
    pub text_color: [u8; 3],
    pub accent_color: [u8; 3],
}

impl Theme {
    /// Convert theme to egui visuals
    pub fn to_egui_visuals(&self) -> egui::Visuals {
        if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        }
    }
}

/// Theme manager
pub struct ThemeManager {
    themes: HashMap<String, Theme>,
    current_theme: String,
}

impl Default for ThemeManager {
    fn default() -> Self {
        let mut themes = HashMap::new();

        // Add default themes
        themes.insert(
            "Dark".to_string(),
            Theme {
                name: "Dark".to_string(),
                dark_mode: true,
                primary_color: [66, 135, 245],
                secondary_color: [100, 100, 100],
                background_color: [30, 30, 30],
                text_color: [255, 255, 255],
                accent_color: [255, 107, 107],
            },
        );

        themes.insert(
            "Light".to_string(),
            Theme {
                name: "Light".to_string(),
                dark_mode: false,
                primary_color: [66, 135, 245],
                secondary_color: [150, 150, 150],
                background_color: [245, 245, 245],
                text_color: [0, 0, 0],
                accent_color: [245, 66, 66],
            },
        );

        themes.insert(
            "Nord".to_string(),
            Theme {
                name: "Nord".to_string(),
                dark_mode: true,
                primary_color: [136, 192, 208],
                secondary_color: [76, 86, 106],
                background_color: [46, 52, 64],
                text_color: [236, 239, 244],
                accent_color: [191, 97, 106],
            },
        );

        themes.insert(
            "Dracula".to_string(),
            Theme {
                name: "Dracula".to_string(),
                dark_mode: true,
                primary_color: [189, 147, 249],
                secondary_color: [68, 71, 90],
                background_color: [40, 42, 54],
                text_color: [248, 248, 242],
                accent_color: [255, 121, 198],
            },
        );

        themes.insert(
            "Gruvbox".to_string(),
            Theme {
                name: "Gruvbox".to_string(),
                dark_mode: true,
                primary_color: [251, 184, 108],
                secondary_color: [60, 56, 54],
                background_color: [40, 40, 40],
                text_color: [235, 219, 178],
                accent_color: [254, 128, 25],
            },
        );

        Self {
            themes,
            current_theme: "Dark".to_string(),
        }
    }
}

impl ThemeManager {
    /// Get the current theme
    pub fn current_theme(&self) -> &Theme {
        self.themes
            .get(&self.current_theme)
            .expect("Current theme should always exist")
    }

    /// Get the current theme name
    pub fn current_theme_name(&self) -> &str {
        &self.current_theme
    }

    /// Set the current theme
    pub fn set_theme(&mut self, name: &str) {
        if self.themes.contains_key(name) {
            self.current_theme = name.to_string();
        }
    }

    /// Get list of available theme names
    pub fn available_themes(&self) -> Vec<&str> {
        self.themes.keys().map(|s| s.as_str()).collect()
    }

    /// Add a custom theme
    pub fn add_theme(&mut self, theme: Theme) {
        self.themes.insert(theme.name.clone(), theme);
    }

    /// Load themes from JSON directory
    pub fn load_themes_from_dir(&mut self, _dir_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        // TODO: Implement loading themes from JSON files
        // This would read .json files from the themes directory
        // and parse them into Theme structs
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_manager_default() {
        let manager = ThemeManager::default();
        assert_eq!(manager.current_theme_name(), "Dark");
        assert!(manager.available_themes().len() > 0);
    }

    #[test]
    fn test_set_theme() {
        let mut manager = ThemeManager::default();
        manager.set_theme("Light");
        assert_eq!(manager.current_theme_name(), "Light");
    }

    #[test]
    fn test_add_custom_theme() {
        let mut manager = ThemeManager::default();
        let custom = Theme {
            name: "Custom".to_string(),
            dark_mode: true,
            primary_color: [255, 0, 0],
            secondary_color: [0, 255, 0],
            background_color: [0, 0, 255],
            text_color: [255, 255, 255],
            accent_color: [255, 255, 0],
        };

        manager.add_theme(custom);
        manager.set_theme("Custom");
        assert_eq!(manager.current_theme_name(), "Custom");
    }
}
