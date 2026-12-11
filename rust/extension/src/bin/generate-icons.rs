fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "icons".into());
    std::fs::create_dir_all(&out)?;
    for size in [16, 48, 128] {
        let png = krds_extension::icons::create_png(size).map_err(std::io::Error::other)?;
        std::fs::write(out.join(format!("icon{size}.png")), &png)?;
        println!("✅ Created icon{size}.png ({} bytes)", png.len());
    }
    Ok(())
}
