use crate::scan::{Candidate, Sigil};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub fan_id: String,
    pub sigil: Sigil,
    pub normalized_signature: String,
    pub source_file: String,
    pub source_line: usize,
    pub language: &'static str,
}

pub fn from_candidate(candidate: &Candidate) -> Option<Signature> {
    let fan_id = match candidate.sigil {
        Sigil::Fan => candidate.name.clone(),
        _ => return None,
    };

    let params = candidate.params.as_deref().unwrap_or("").trim();
    let normalized_signature = if params.is_empty() {
        format!("@fan(\"{}\")", fan_id)
    } else {
        format!("@fan(\"{}\", {})", fan_id, normalize_params(params))
    };

    let language = match candidate.language {
        crate::scan::Language::Rust => "rust",
        crate::scan::Language::Python => "python",
        crate::scan::Language::Php => "php",
        crate::scan::Language::Node => "node",
        crate::scan::Language::Unknown => return None,
    };

    Some(Signature {
        fan_id,
        sigil: candidate.sigil,
        normalized_signature,
        source_file: candidate.file.to_string_lossy().to_string(),
        source_line: candidate.line,
        language,
    })
}

fn normalize_params(raw: &str) -> String {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(",")
}
