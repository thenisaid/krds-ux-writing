use krds_generation_core::port::{Config, Platform};

#[test]
fn edge_production_origin_keeps_the_native_five_and_conditional_lan_policy() {
    let fixed = [
        "https://thenisaid.github.io",
        "http://localhost:3000",
        "http://127.0.0.1:3000",
        "http://localhost:8300",
        "http://127.0.0.1:8300",
    ];
    let production = "https://krds-ux-writing.vercel.app";
    let lan = "http://192.0.2.20:3000";
    for platform in [Platform::Native, Platform::Vercel, Platform::Cloudflare] {
        let mut config = Config::from_env(platform);
        for origin in fixed {
            assert!(config.accepts_origin(origin), "{platform:?}: {origin}");
        }
        assert_eq!(
            config.accepts_origin(production),
            platform != Platform::Native
        );
        assert!(!config.accepts_origin(lan));
        config.lan_origin = Some(lan.into());
        assert_eq!(config.accepts_origin(lan), platform == Platform::Native);
        for denied in [
            "",
            "null",
            "http://krds-ux-writing.vercel.app",
            "https://krds-ux-writing.vercel.app/",
            "https://krds-ux-writing.vercel.app.evil.example",
            "https://evil.example",
            "https://KRDS-UX-WRITING.vercel.app",
        ] {
            assert!(!config.accepts_origin(denied), "{platform:?}: {denied}");
        }
    }
}
