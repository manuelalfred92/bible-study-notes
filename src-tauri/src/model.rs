//! Gemeinsame Modell-Typen.

use serde::{Deserialize, Serialize};

/// Feste Notiz-Kategorien; werden in Rust validiert (Spec: notes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    #[serde(rename = "Allgemein")]
    Allgemein,
    #[serde(rename = "Arbeitsheft")]
    Arbeitsheft,
    #[serde(rename = "Kongress")]
    Kongress,
}

impl Category {
    /// Alle Kategorien in Anzeigereihenfolge (Nutze die UI-Kategorieliste).
    #[allow(dead_code)]
    pub const ALL: [Category; 3] = [
        Category::Allgemein,
        Category::Arbeitsheft,
        Category::Kongress,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Category::Allgemein => "Allgemein",
            Category::Arbeitsheft => "Arbeitsheft",
            Category::Kongress => "Kongress",
        }
    }

    /// Exakte Zuordnung aus gespeichertem Text (DB/Backup); nichts erraten.
    pub fn parse(value: &str) -> Option<Category> {
        match value {
            "Allgemein" => Some(Category::Allgemein),
            "Arbeitsheft" => Some(Category::Arbeitsheft),
            "Kongress" => Some(Category::Kongress),
            _ => None,
        }
    }
}

/// Gültige Quellen-Typen für Notizen.
pub const SOURCE_KINDS: [&str; 3] = ["manual", "paste", "workbook"];