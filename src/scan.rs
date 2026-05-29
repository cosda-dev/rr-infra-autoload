use std::path::{Path, PathBuf};

use regex::Regex;
use walkdir::WalkDir;

use crate::error::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sigil {
    Fan,
    Ze,
    Rac,
    Hp,
    Pay,
}

impl Sigil {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "fan" => Some(Self::Fan),
            "ze" => Some(Self::Ze),
            "rac" => Some(Self::Rac),
            "hp" => Some(Self::Hp),
            "pay" => Some(Self::Pay),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    Python,
    Php,
    Node,
    Unknown,
}

impl Language {
    pub fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|e| e.to_str()) {
            Some("rs") => Self::Rust,
            Some("py") => Self::Python,
            Some("php") => Self::Php,
            Some("js") | Some("ts") | Some("tsx") => Self::Node,
            _ => Self::Unknown,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub sigil: Sigil,
    pub name: String,
    pub params: Option<String>,
    pub file: PathBuf,
    pub line: usize,
    pub language: Language,
}

pub fn scan_candidates(root: &Path) -> Result<Vec<Candidate>> {
    let mut out = Vec::new();
    let re = Regex::new(
        r#"(?m)^\s*(?:#\[|@)(?P<sigil>fan|ze|rac|hp|pay)\s*\(\s*\"(?P<name>[^\"]+)\"\s*(?:,\s*(?P<params>[^\)]*))?\)\s*\]?"#,
    )
    .expect("regex is valid");

    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !is_ignored_dir(e.path()))
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();
        let lang = Language::from_path(path);
        if matches!(lang, Language::Unknown) {
            continue;
        }

        let content = match std::fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        for cap in re.captures_iter(&content) {
            let sigil = match cap.name("sigil").and_then(|m| Sigil::parse(m.as_str())) {
                Some(s) => s,
                None => continue,
            };

            let start = cap.get(0).map(|m| m.start()).unwrap_or_default();
            let line = content[..start].bytes().filter(|b| *b == b'\n').count() + 1;

            let name = cap
                .name("name")
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();

            let params = cap.name("params").map(|m| m.as_str().trim().to_string());

            out.push(Candidate {
                sigil,
                name,
                params,
                file: path.to_path_buf(),
                line,
                language: lang,
            });
        }
    }

    Ok(out)
}

fn is_ignored_dir(path: &Path) -> bool {
    path.components().any(|c| {
        let s = c.as_os_str().to_string_lossy();
        matches!(s.as_ref(), ".git" | "target" | "node_modules" | "__pycache__")
    })
}
