use sha3::{Digest, Sha3_256};

use crate::signature::Signature;

pub fn compute_fah(signature: &Signature, version: &str, abi: &str, deps_fah: &[String], ze_level: &str) -> String {
    let mut deps = deps_fah.to_vec();
    deps.sort();

    let payload = format!(
        "{}|{}|{}|{}|{}|{}",
        signature.fan_id.to_lowercase(),
        version.trim(),
        signature.normalized_signature,
        abi.trim(),
        deps.join(","),
        ze_level.trim().to_lowercase()
    );

    let mut hasher = Sha3_256::new();
    hasher.update(payload.as_bytes());
    let digest = hasher.finalize();
    format!("sha3:{}", hex_lower(&digest))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
