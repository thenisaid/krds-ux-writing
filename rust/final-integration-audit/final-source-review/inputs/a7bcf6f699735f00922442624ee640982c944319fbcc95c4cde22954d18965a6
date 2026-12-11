use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

fn main() -> Result<(), Box<dyn Error>> {
    let source = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let generated = [
        embed(&source.join("bundle"), "")?,
        embed(&source.join("supplemental/v1/bundle"), "SUPPLEMENTAL_")?,
        embed(&source.join("supplemental/v3/bundle"), "INTEGRATION_AUDIT_")?,
        embed(&source.join("supplemental/v4/bundle"), "LINT_BASE_")?,
    ]
    .concat();
    fs::write(
        PathBuf::from(std::env::var("OUT_DIR")?).join("objects.rs"),
        generated,
    )?;
    println!("cargo:rerun-if-changed=immutable-records.json");
    println!("cargo:rerun-if-changed=supplemental/v2/immutable-records.json");
    Ok(())
}

fn embed(bundle: &Path, prefix: &str) -> Result<String, Box<dyn Error>> {
    let bytes = fs::read(bundle.join("manifest.json"))?;
    let expected = fs::read_to_string(bundle.join("manifest.sha256"))?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if expected.trim() != digest {
        return Err("fixture manifest seal differs".into());
    }
    let manifest: Value = serde_json::from_slice(&bytes)?;
    let objects = manifest["objects"].as_object().ok_or("objects missing")?;
    let mut generated = format!(
        "pub const {prefix}MANIFEST_SHA256: &str = {digest:?};\npub const {prefix}OBJECTS: &[(&str, &[u8])] = &[\n"
    );
    for (hash, object) in objects {
        if hash.len() != 64
            || !hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("invalid fixture object digest".into());
        }
        let file = bundle.join("objects").join(format!("{hash}.gz"));
        let compressed = fs::read(&file)?;
        if object["gzip_sha256"].as_str() != Some(&format!("{:x}", Sha256::digest(&compressed)))
            || object["gzip_bytes"].as_u64() != Some(compressed.len() as u64)
        {
            return Err(format!("compressed fixture object differs: {hash}").into());
        }
        println!("cargo:rerun-if-changed={}", file.display());
        generated.push_str(&format!(
            "({hash:?}, include_bytes!({:?})),\n",
            file.to_str().ok_or("non UTF-8 build location")?
        ));
    }
    generated.push_str("];\n");
    println!(
        "cargo:rerun-if-changed={}",
        bundle.join("manifest.json").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        bundle.join("manifest.sha256").display()
    );
    Ok(generated)
}
