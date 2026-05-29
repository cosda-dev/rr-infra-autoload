use std::path::{Path, PathBuf};

use crate::error::{AutoloadError, Result};
use crate::fah::compute_fah;
use crate::meta::{write_meta_ail, ArtifactMeta, Fah, SignatureInfo, SourceInfo, ZeInfo};
use crate::registry::sync_fan_list;
use crate::scan::scan_candidates;
use crate::signature::from_candidate;

#[derive(Clone, Debug)]
pub struct DepConfig {
    pub source_root: PathBuf,
    pub output_root: PathBuf,
    pub registry_path: PathBuf,
    pub version: String,
    pub kind: String,
    pub abi: String,
    pub ze_level: String,
    pub ze_score: f32,
    pub signer: String,
}

impl Default for DepConfig {
    fn default() -> Self {
        Self {
            source_root: PathBuf::from("."),
            output_root: PathBuf::from("canon/meta"),
            registry_path: PathBuf::from("canon/fan-list.ail"),
            version: "0.1.0".to_string(),
            kind: "FEM".to_string(),
            abi: "native".to_string(),
            ze_level: "standard".to_string(),
            ze_score: 0.9,
            signer: "org.actor.id".to_string(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DepOutcome {
    pub scanned_candidates: usize,
    pub signatures: usize,
    pub emitted_meta: Vec<PathBuf>,
    pub registry_file: Option<PathBuf>,
}

#[derive(Default)]
pub struct DepEngine;

impl DepEngine {
    pub fn run(&self, config: &DepConfig) -> Result<DepOutcome> {
        if !config.source_root.exists() {
            return Err(AutoloadError::MissingRoot(config.source_root.clone()));
        }

        let candidates = scan_candidates(&config.source_root)?;

        let mut outcome = DepOutcome {
            scanned_candidates: candidates.len(),
            ..DepOutcome::default()
        };

        let mut metas = Vec::new();
        for candidate in &candidates {
            let Some(sig) = from_candidate(candidate) else {
                continue;
            };

            let fah = compute_fah(&sig, &config.version, &config.abi, &[], &config.ze_level);
            let artifact = ArtifactMeta {
                fan: sig.fan_id.clone(),
                version: config.version.clone(),
                kind: config.kind.clone(),
                fah: Fah {
                    algo: "sha3-256".to_string(),
                    value: fah,
                },
                signature: SignatureInfo {
                    lang: sig.language.to_string(),
                    entry: sig.fan_id.clone(),
                    abi: config.abi.clone(),
                    normalized: sig.normalized_signature,
                },
                source: SourceInfo {
                    file: sig.source_file,
                    line: sig.source_line,
                    repo: None,
                    commit: None,
                },
                ze: ZeInfo {
                    level: config.ze_level.clone(),
                    score: config.ze_score,
                    signer: config.signer.clone(),
                },
                deps: Vec::new(),
            };

            let out_dir = artifact_output_dir(&config.output_root, &artifact.fan);
            let (yaml, md) = write_meta_ail(&out_dir, &artifact)?;
            outcome.emitted_meta.push(yaml);
            outcome.emitted_meta.push(md);
            outcome.signatures += 1;
            metas.push(artifact);
        }

        if !metas.is_empty() {
            if let Some(parent) = config.registry_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let reg = sync_fan_list(&config.registry_path, &metas)?;
            outcome.registry_file = Some(reg);
        }

        Ok(outcome)
    }
}

fn artifact_output_dir(base: &Path, fan: &str) -> PathBuf {
    let clean = fan.replace(['/', ':', '.'], "_");
    base.join(clean)
}
