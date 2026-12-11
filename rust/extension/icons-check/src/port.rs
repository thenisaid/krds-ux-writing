#![forbid(unsafe_code)]

use base64::Engine;

/// Port of `characterize` (`index.ts:2`).
pub fn characterize(input: String) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_str(&input).map_err(|e| e.to_string())?;
    let size = v["size"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("RangeError: invalid icon size")?;
    let png = krds_extension::icons::create_png(size)?;
    serde_json::to_string(&base64::engine::general_purpose::STANDARD.encode(png))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn generates_real_png() {
        assert!(
            super::characterize("{\"size\":16}".into()).is_ok_and(|s| s.starts_with("\"iVBOR"))
        );
    }
}
