use ratatui::style::{Color, Modifier};
use serde::{Deserialize, Serialize};

use super::Style;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct MarkdownStyles {
    pub heading1: Style,
    pub heading2: Style,
    pub heading3: Style,
    pub subheading: Style,
    pub quote: Style,
    pub marker: Style,
    pub inline_code: Style,
    pub code_block: Style,
    pub link: Style,
    pub completed_task: Style,
}

impl Default for MarkdownStyles {
    fn default() -> Self {
        let accent = Style {
            fg: Some(Color::LightBlue),
            ..Style::default()
        };
        Self {
            heading1: Style {
                modifiers: Modifier::BOLD | Modifier::UNDERLINED,
                ..accent
            },
            heading2: Style {
                modifiers: Modifier::BOLD,
                ..accent
            },
            heading3: Style {
                modifiers: Modifier::BOLD,
                ..Style::default()
            },
            subheading: Style {
                modifiers: Modifier::ITALIC | Modifier::BOLD,
                ..Style::default()
            },
            quote: Style {
                modifiers: Modifier::ITALIC,
                ..Style::default()
            },
            marker: accent,
            inline_code: Style {
                fg: Some(Color::LightCyan),
                ..Style::default()
            },
            code_block: Style {
                fg: Some(Color::White),
                bg: Some(Color::DarkGray),
                ..Style::default()
            },
            link: Style {
                modifiers: Modifier::UNDERLINED,
                ..accent
            },
            completed_task: Style {
                modifiers: Modifier::DIM | Modifier::CROSSED_OUT,
                ..Style::default()
            },
        }
    }
}
