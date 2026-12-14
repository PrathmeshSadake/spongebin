//! Everything name-related comes from /brand.json. Nothing else in the code spells out the app name.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Brand {
    pub name: String,
    pub slug: String,
    pub bundle_id: String,
    pub tagline: String,
    pub publisher: String,
    pub copyright: String,
    pub version: String,
    /// Settings folder. Deliberately separate from the name, so a rename keeps settings and history.
    pub data_dir: String,
}

pub fn get() -> &'static Brand {
    static B: OnceLock<Brand> = OnceLock::new();
    B.get_or_init(|| {
        serde_json::from_str(include_str!("../../../brand.json")).expect("brand.json is valid")
    })
}
