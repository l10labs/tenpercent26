//! Theme module - colors and styling constants for the brutalist UI
//!
//! This module centralizes all visual styling to maintain consistency
//! across the UI and make it easy to adjust the look and feel.

use bevy::prelude::*;

use crate::config;

// =============================================================================
// Color Palette
// =============================================================================

/// Primary accent color (orange-red)
pub fn primary() -> Color {
    Color::srgb(config::COLOR_PRIMARY.0, config::COLOR_PRIMARY.1, config::COLOR_PRIMARY.2)
}

/// Highlight color (yellow)
pub fn highlight() -> Color {
    Color::srgb(config::COLOR_HIGHLIGHT.0, config::COLOR_HIGHLIGHT.1, config::COLOR_HIGHLIGHT.2)
}

/// Black
pub fn black() -> Color {
    Color::srgb(config::COLOR_BLACK.0, config::COLOR_BLACK.1, config::COLOR_BLACK.2)
}

/// White
pub fn white() -> Color {
    Color::srgb(config::COLOR_WHITE.0, config::COLOR_WHITE.1, config::COLOR_WHITE.2)
}

/// Gray (for muted text)
pub fn gray() -> Color {
    Color::srgb(config::COLOR_GRAY.0, config::COLOR_GRAY.1, config::COLOR_GRAY.2)
}

/// Dark gray (for labels)
pub fn dark_gray() -> Color {
    Color::srgb(config::COLOR_DARK_GRAY.0, config::COLOR_DARK_GRAY.1, config::COLOR_DARK_GRAY.2)
}

/// Light gray (for subtle accents)
pub fn light_gray() -> Color {
    Color::srgb(config::COLOR_LIGHT_GRAY.0, config::COLOR_LIGHT_GRAY.1, config::COLOR_LIGHT_GRAY.2)
}

// =============================================================================
// Typography
// =============================================================================

pub mod font_size {
    pub const TINY: f32 = 10.0;
    pub const SMALL: f32 = 11.0;
    pub const BODY: f32 = 14.0;
    pub const LABEL: f32 = 20.0;
    pub const HEADING: f32 = 24.0;
    pub const INFO: f32 = 28.0;
    pub const DISPLAY: f32 = 48.0;
    pub const HERO: f32 = 56.0;
    pub const TITLE: f32 = 64.0;
}

// =============================================================================
// Spacing
// =============================================================================

pub mod spacing {
    use crate::config;
    
    pub const SMALL: f32 = config::GAP_SMALL;
    pub const MEDIUM: f32 = config::GAP_MEDIUM;
    pub const LARGE: f32 = 30.0;
}

// =============================================================================
// Utilities
// =============================================================================

/// Format a number with commas for readability
pub fn format_number(n: u32) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}
