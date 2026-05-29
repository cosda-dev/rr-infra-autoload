use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::meta::ArtifactMeta;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FanRegistry {
    pub version: String,
    pub entries: Vec<FanEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FanEntry {
    pub fan: String,
    pub fah: String,
    pub kind: String,
    pub artifact_path: String,
    pub abi: String,
    pub ze_required: String,
    pub status: String,
}

pub fn sync_fan_list(path: &Path, metas: &[ArtifactMeta]) -> Result<PathBuf> {
    let mut registry = if path.exists() {
        let raw = std::fs::read_to_string(path)?;
        serde_yaml::from_str::<FanRegistry>(&raw).unwrap_or_default()
    } else {
        FanRegistry {
            version: "2026.04".to_string(),
            entries: Vec::new(),
        }
    };

    for m in metas {
        let candidate = FanEntry {
            fan: m.fan.clone(),
            fah: m.fah.value.clone(),
            kind: m.kind.clone(),
            artifact_path: m.source.file.clone(),
            abi: m.signature.abi.clone(),
            ze_required: m.ze.level.clone(),
            status: "ACTIVE".to_string(),
        };

        if let Some(existing) = registry.entries.iter_mut().find(|e| e.fan == candidate.fan) {
            *existing = candidate;
        } else {
            registry.entries.push(candidate);
        }
    }

    registry.entries.sort_by(|a, b| a.fan.cmp(&b.fan));
    let serialized = serde_yaml::to_string(&registry)?;
    std::fs::write(path, serialized.as_bytes())?;
    Ok(path.to_path_buf())
}
