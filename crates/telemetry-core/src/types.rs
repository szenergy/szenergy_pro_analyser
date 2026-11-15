use std::collections::HashMap;

use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePreview {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheets: Option<Vec<String>>,
    #[serde(rename = "selectedSheet", skip_serializing_if = "Option::is_none")]
    pub selected_sheet: Option<String>,
    #[serde(rename = "finiteCounts")]
    pub finite_counts: Vec<usize>,
    #[serde(rename = "totalRows")]
    pub total_rows: usize,
    /// First row contained data, not names; columns are generated `Column N` placeholders.
    #[serde(default)]
    pub headerless: bool,
}

#[derive(Debug, Clone)]
pub struct RawTable {
    pub columns: Vec<String>,
    /// Column-major f64 arrays; length of each inner Vec equals `row_count`.
    /// Missing/non-numeric entries are `f64::NAN`.
    pub data: Vec<Vec<f64>>,
    pub row_count: usize,
    pub headerless: bool,
}

/// Placeholder names for files without a header row.
pub fn generated_column_names(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("Column {i}")).collect()
}

impl RawTable {
    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c == name)
    }

    pub fn column(&self, name: &str) -> Option<&[f64]> {
        self.column_index(name).map(|i| self.data[i].as_slice())
    }
}

fn default_factor() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelTransform {
    #[serde(default = "default_factor")]
    pub factor: f64,
    #[serde(default)]
    pub offset: f64,
}

impl Default for ChannelTransform {
    fn default() -> Self {
        Self {
            factor: 1.0,
            offset: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupChannelOverride {
    pub channel: String,
    #[serde(default = "default_factor")]
    pub factor: f64,
    #[serde(default)]
    pub offset: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelGroupDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub unit: String,
    #[serde(default)]
    pub channels: Vec<String>,
    #[serde(default)]
    pub transforms: HashMap<String, ChannelTransform>,
}

/// JS callers pass optional fields as `undefined`/`null`; serde_wasm_bindgen only applies
/// `#[serde(default)]` to absent keys, so present-but-nullish values need this.
fn nullish_as_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseSessionConfig {
    pub session_id: String,
    pub file_name: String,
    #[serde(default)]
    pub sheet_name: Option<String>,
    #[serde(default)]
    pub lap_col: String,
    #[serde(default)]
    pub time_col: Option<String>,
    #[serde(default)]
    pub dist_col: Option<String>,
    #[serde(default)]
    pub gap_time_threshold: Option<f64>,
    #[serde(default)]
    pub gap_dist_threshold: Option<f64>,
    #[serde(default, deserialize_with = "nullish_as_default")]
    pub group_overrides: HashMap<String, GroupChannelOverride>,
    #[serde(default, deserialize_with = "nullish_as_default")]
    pub lapless: bool,
    /// Source column -> user-chosen name (headerless files); applied before role mapping.
    #[serde(default, deserialize_with = "nullish_as_default")]
    pub column_names: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LapSummary {
    pub lap_number: i32,
    pub duration: f64,
    pub distance: f64,
    pub sample_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub name: String,
    pub sheet_name: Option<String>,
    pub channels: Vec<String>,
    pub skipped_channels: Vec<String>,
    pub available_columns: Vec<String>,
    /// Columns as found in the file before `column_names` renaming (file signature input).
    #[serde(default)]
    pub source_columns: Vec<String>,
    pub lap_col: String,
    pub time_col: Option<String>,
    pub dist_col: Option<String>,
    pub has_time: bool,
    pub has_dist: bool,
    pub laps: Vec<LapSummary>,
    pub gap_time_threshold: Option<f64>,
    pub gap_dist_threshold: Option<f64>,
    #[serde(default)]
    pub group_overrides: HashMap<String, GroupChannelOverride>,
    #[serde(default)]
    pub lapless: bool,
    #[serde(default)]
    pub column_names: HashMap<String, String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapData {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub distance: Option<Vec<f64>>,
}
