//! The model index and the model files, made by the `build_data` tool
//! (src/bin) and served beside the page in `data/`.

use serde::{Deserialize, Serialize};

/// The database the validated models come from.
pub const DATABASE: &str = "https://github.com/INFLECT-Praenora/inflect-models-db";

/// The address of a model's file, relative to the page.
pub fn file_url(file: &str) -> String {
    format!("data/files/{file}")
}

pub async fn fetch_index() -> Result<Vec<ModelEntry>, String> {
    parse_index(&fetch_text("data/index.json").await?)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Index {
    pub models: Vec<ModelEntry>,
}

/// Where a model came from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// The model store: added without checks.
    #[default]
    Store,
    /// inflect-models-db: checked against its paper.
    Validated,
    /// A file opened from the reader's computer.
    Local,
}

impl Origin {
    pub fn label(self) -> &'static str {
        match self {
            Origin::Store => "not validated",
            Origin::Validated => "validated",
            Origin::Local => "your file",
        }
    }
}

/// One model's metadata. What is not known is empty.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelEntry {
    /// The file's path in the store without its extension, or the folder's
    /// name in the database.
    pub id: String,
    pub origin: Origin,
    pub name: String,
    /// The paper's title, authors and journal. The journal is written with
    /// its year, volume and pages.
    pub title: String,
    pub authors: Vec<String>,
    pub journal: String,
    pub year: Option<i32>,
    /// Who made the model.
    pub creators: Vec<String>,
    pub doi: String,
    pub pubmed: String,
    /// The model's BioModels id, if it is deposited there.
    pub biomodels: String,
    pub synopsis: String,
    pub stats: crate::stats::Summary,
    /// The SBML file, for [`file_url`].
    pub file: String,
    /// The Antimony file, if the model was written in Antimony.
    pub antimony: Option<String>,
    // The rest is known only for models from inflect-models-db.
    pub folder_url: String,
    pub provenance: String,
    pub states: Vec<StateVariable>,
    pub validation: Option<Validation>,
    pub figures: Vec<Figure>,
    /// The model's interaction network ([`crate::network::Network`]), for
    /// [`file_url`]; empty if it has none.
    pub network: String,
}

impl ModelEntry {
    /// Takes the year from the journal line.
    pub fn set_year(&mut self) {
        self.year = self
            .journal
            .split(|c: char| !c.is_ascii_digit())
            .filter(|w| w.len() == 4)
            .filter_map(|w| w.parse().ok())
            .find(|y| (1900..2100).contains(y));
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateVariable {
    pub id: String,
    pub meaning: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Figure {
    pub file: String,
    pub caption: String,
}

/// The published results a model must reproduce, from its card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Validation {
    pub description: String,
    pub start: f64,
    pub end: f64,
    pub units: String,
    pub scenarios: Vec<Scenario>,
    pub threshold: Option<Threshold>,
    pub rel_change_below: Option<f64>,
    pub oracle: Option<Oracle>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    pub description: String,
    pub initials: Vec<Initial>,
    pub expect: Vec<Expected>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Initial {
    pub id: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expected {
    pub id: String,
    pub target: f64,
    pub tol: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Threshold {
    pub variable: String,
    pub low: f64,
    pub high: f64,
    pub readout: String,
    pub healthy_below: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Oracle {
    pub file: String,
    pub nrmse_below: f64,
}

/// Parses the index.
pub fn parse_index(text: &str) -> Result<Vec<ModelEntry>, String> {
    serde_json::from_str::<Index>(text)
        .map(|index| index.models)
        .map_err(|e| format!("The model index could not be read: {e}"))
}

/// Downloads a text file.
pub async fn fetch_text(url: &str) -> Result<String, String> {
    let response = gloo_net::http::Request::get(url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !response.ok() {
        return Err(format!("Download failed: HTTP {} for {url}", response.status()));
    }
    response.text().await.map_err(|e| format!("Download failed: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn years_and_missing_fields() {
        let mut e = ModelEntry { journal: "Nature. 2000 Jan; 403(6767):335-338".into(), ..Default::default() };
        e.set_year();
        assert_eq!(e.year, Some(2000));
        let models = parse_index(r#"{"models": [{"id": "x", "origin": "validated"}]}"#).unwrap();
        assert_eq!(models[0].origin, Origin::Validated);
        assert!(models[0].validation.is_none());
    }
}
