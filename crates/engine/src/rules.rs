use crate::{paths, Safety};
use serde::Deserialize;
use std::path::Path;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Whole,
    Contents,
    Each,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub app: String,
    pub name: Option<String>,
    pub what: String,
    pub rebuild: String,
    pub safety: Safety,
    pub mode: Mode,
    #[serde(default)]
    pub min_age_days: u64,
    /// With `each`: never list the most recently changed child.
    #[serde(default)]
    pub keep_newest: bool,
    #[serde(default)]
    pub process: Vec<String>,
    pub macos: Vec<String>,
    pub windows: Vec<String>,
    #[serde(skip)]
    pub group: String,
}

impl Rule {
    pub fn patterns(&self) -> &[String] {
        if cfg!(windows) { &self.windows } else { &self.macos }
    }
}

macro_rules! files { ($($g:literal),*) => { [$(($g, include_str!(concat!("../../../rules/", $g, ".json")))),*] } }

pub fn all() -> &'static [Rule] {
    static R: OnceLock<Vec<Rule>> = OnceLock::new();
    R.get_or_init(|| {
        let mut out = vec![];
        for (group, text) in files!("browser", "app", "developer", "ai", "system", "privacy", "personal") {
            let mut rules: Vec<Rule> = serde_json::from_str(text).unwrap_or_else(|e| panic!("rules/{group}.json: {e}"));
            rules.iter_mut().for_each(|r| r.group = group.into());
            out.extend(rules);
        }
        out
    })
}

/// A note for a folder in the disk map, if a rule describes it.
pub fn describe(path: &Path) -> Option<&'static Rule> {
    static P: OnceLock<Vec<(glob::Pattern, &'static Rule)>> = OnceLock::new();
    let pats = P.get_or_init(|| {
        all().iter().flat_map(|r| r.patterns().iter().filter_map(move |p| {
            let full = paths::expand(p)?;
            glob::Pattern::new(&full.to_string_lossy()).ok().map(|g| (g, r))
        })).collect()
    });
    let opts = glob::MatchOptions { case_sensitive: false, require_literal_separator: true, require_literal_leading_dot: false };
    pats.iter().find(|(g, _)| g.matches_path_with(path, opts)).map(|(_, r)| *r)
}
