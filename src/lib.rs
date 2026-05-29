//! rr-infra-autoload
//! DEP engine core for universal decorator detection and canonical meta.ail emission.

pub mod dep;
pub mod error;
pub mod fah;
pub mod meta;
pub mod registry;
pub mod scan;
pub mod signature;

pub use dep::{DepConfig, DepEngine, DepOutcome};
pub use error::{AutoloadError, Result};
pub use meta::{ArtifactMeta, SignatureInfo, SourceInfo, ZeInfo};
pub use scan::{Candidate, Language, Sigil};
pub use signature::Signature;
