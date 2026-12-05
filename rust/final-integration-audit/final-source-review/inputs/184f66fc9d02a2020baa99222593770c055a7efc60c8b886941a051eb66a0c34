//! Lossless reference inputs for an exclusively owned private validation view.
//! The product crates do not depend on this crate.
mod capture;
mod manifest;
mod staging;

pub use capture::{Selection, capture};
pub use manifest::{Entry, Kind, Manifest, Object, SCHEMA};
pub use staging::{Archive, ModeLimitation, Verification, verify_immutable};

pub type Result<T> = std::result::Result<T, String>;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/objects.rs"));
}

pub const MANIFEST_BYTES: &[u8] = include_bytes!("../bundle/manifest.json");
pub const IMMUTABLE_RECORDS: &[u8] = include_bytes!("../immutable-records.json");
pub const SUPPLEMENTAL_MANIFEST_BYTES: &[u8] =
    include_bytes!("../supplemental/v1/bundle/manifest.json");
pub const SUPPLEMENTAL_IMMUTABLE_RECORDS: &[u8] =
    include_bytes!("../supplemental/v2/immutable-records.json");
pub const INTEGRATION_AUDIT_MANIFEST_BYTES: &[u8] =
    include_bytes!("../supplemental/v3/bundle/manifest.json");
pub const LINT_BASE_MANIFEST_BYTES: &[u8] =
    include_bytes!("../supplemental/v4/bundle/manifest.json");

pub fn embedded_archive() -> Result<Archive<'static>> {
    Archive::new(MANIFEST_BYTES, embedded::MANIFEST_SHA256, embedded::OBJECTS)
}

pub fn supplemental_archive() -> Result<Archive<'static>> {
    Archive::new(
        SUPPLEMENTAL_MANIFEST_BYTES,
        embedded::SUPPLEMENTAL_MANIFEST_SHA256,
        embedded::SUPPLEMENTAL_OBJECTS,
    )
}

pub fn integration_audit_archive() -> Result<Archive<'static>> {
    Archive::new(
        INTEGRATION_AUDIT_MANIFEST_BYTES,
        embedded::INTEGRATION_AUDIT_MANIFEST_SHA256,
        embedded::INTEGRATION_AUDIT_OBJECTS,
    )
}

pub fn lint_base_archive() -> Result<Archive<'static>> {
    Archive::new(
        LINT_BASE_MANIFEST_BYTES,
        embedded::LINT_BASE_MANIFEST_SHA256,
        embedded::LINT_BASE_OBJECTS,
    )
}

#[derive(Debug, serde::Serialize)]
pub struct CompleteVerification {
    #[serde(flatten)]
    pub original: Verification,
    pub supplemental: Verification,
    pub integration_audit: Verification,
    pub lint_base: Verification,
}

pub fn materialize(root: &std::path::Path) -> Result<CompleteVerification> {
    let original = embedded_archive()?;
    let supplemental = supplemental_archive()?;
    let integration_audit = integration_audit_archive()?;
    let lint_base = lint_base_archive()?;
    original
        .combine(&supplemental)?
        .combine(&integration_audit)?
        .combine(&lint_base)?
        .materialize(root)?;
    Ok(CompleteVerification {
        original: original.verify(root)?,
        supplemental: supplemental.verify(root)?,
        integration_audit: integration_audit.verify(root)?,
        lint_base: lint_base.verify(root)?,
    })
}

pub fn verify(root: &std::path::Path) -> Result<CompleteVerification> {
    Ok(CompleteVerification {
        original: embedded_archive()?.verify(root)?,
        supplemental: supplemental_archive()?.verify(root)?,
        integration_audit: integration_audit_archive()?.verify(root)?,
        lint_base: lint_base_archive()?.verify(root)?,
    })
}

pub fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}
