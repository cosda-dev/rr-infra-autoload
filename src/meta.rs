use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{AutoloadError, Result};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArtifactMeta {
    pub fan: String,
    pub version: String,
    pub kind: String,
    pub fah: Fah,
    pub signature: SignatureInfo,
    pub source: SourceInfo,
    pub ze: ZeInfo,
    #[serde(default)]
    pub deps: Vec<DepRef>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Fah {
    pub algo: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SignatureInfo {
    pub lang: String,
    pub entry: String,
    pub abi: String,
    pub normalized: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SourceInfo {
    pub file: String,
    pub line: usize,
    pub repo: Option<String>,
    pub commit: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ZeInfo {
    pub level: String,
    pub score: f32,
    pub signer: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DepRef {
    pub fan: String,
    pub fah: String,
}

pub fn write_meta_ail(dir: &Path, artifact: &ArtifactMeta) -> Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(dir)?;

    let yaml_path = dir.join("meta.ail");
    let md_path = dir.join("meta.ail.md");

    let yaml = serde_yaml::to_string(artifact)?;
    std::fs::write(&yaml_path, yaml.as_bytes())?;

    let md = format!(
        "# meta.ail\n\nCanonical artifact identity for `{}`.\n\n```yaml\n{}\n```\n",
        artifact.fan,
        serde_yaml::to_string(artifact)?
    );
    std::fs::write(&md_path, md.as_bytes())?;

    Ok((yaml_path, md_path))
}

pub fn read_meta_ail_or_legacy(dir: &Path) -> Result<Option<ArtifactMeta>> {
    let canonical = dir.join("meta.ail");
    if canonical.exists() {
        let raw = std::fs::read_to_string(&canonical)?;
        return Ok(Some(serde_yaml::from_str(&raw)?));
    }

    let legacy = dir.join(".ail-meta");
    if legacy.exists() {
        let raw = std::fs::read_to_string(&legacy)?;
        return Ok(Some(serde_yaml::from_str(&raw)?));
    }

    Ok(None)
}

pub fn ensure_parent(path: &Path) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| AutoloadError::InvalidFileName(path.to_path_buf()))?;
    std::fs::create_dir_all(parent)?;
    Ok(())
}
