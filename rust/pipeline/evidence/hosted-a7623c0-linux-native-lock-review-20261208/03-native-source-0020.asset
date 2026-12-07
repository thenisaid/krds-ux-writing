use std::{ffi::OsStr, fs::OpenOptions, io};

/// Registers the opt-in app-replay fallback log without inventing any events.
/// The compiled native entry point has no original-runtime dispatch path.
pub fn register(path: Option<&OsStr>) -> io::Result<()> {
    if let Some(path) = path {
        OpenOptions::new().create(true).append(true).open(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "krds-app-replay-accounting-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn disabled_measurement_needs_no_file() {
        register(None).unwrap();
    }

    #[test]
    fn registration_preserves_existing_events_and_never_writes_a_count() {
        let scratch = Scratch::new();
        let path = scratch.0.join("fallbacks.jsonl");
        register(Some(path.as_os_str())).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"");
        let events = b"{\"unit\":\"existing-observation\"}\n";
        fs::write(&path, events).unwrap();
        register(Some(path.as_os_str())).unwrap();
        assert_eq!(fs::read(&path).unwrap(), events);
    }

    #[test]
    fn unavailable_measurement_is_an_error() {
        let scratch = Scratch::new();
        let path = scratch.0.join("absent").join("fallbacks.jsonl");
        assert_eq!(
            register(Some(path.as_os_str())).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(!path.exists());
    }
}
