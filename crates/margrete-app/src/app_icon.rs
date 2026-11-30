//! The application icon, embedded in the binary.
//!
//! Windows gets the icon as a PE resource (see `build.rs`). On Linux, X11 takes the window
//! icon as pixels (`_NET_WM_ICON`), while Wayland compositors look the icon up by the window's
//! app id in the desktop entry and icon theme; [`integrate`] writes those on first run so a
//! release binary shows its icon without an installer.

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

/// The window's app id, which Wayland matches against `margrete.desktop` and the `margrete` icon.
pub(crate) const APP_ID: &str = "margrete";

/// The icon at each size the hicolor theme gets, as `(pixels, PNG bytes)`.
#[cfg(target_os = "linux")]
const PNGS: [(u32, &[u8]); 6] = [
    (16, include_bytes!("../assets/icon/margrete-16.png")),
    (32, include_bytes!("../assets/icon/margrete-32.png")),
    (48, include_bytes!("../assets/icon/margrete-48.png")),
    (64, include_bytes!("../assets/icon/margrete-64.png")),
    (128, include_bytes!("../assets/icon/margrete-128.png")),
    (256, include_bytes!("../assets/icon/margrete-256.png")),
];

/// The window icon pixels for X11; `None` elsewhere, where the platform finds the icon itself.
#[cfg(target_os = "linux")]
pub(crate) fn window_icon() -> Option<Arc<image::RgbaImage>> {
    // 64 px: large enough for task switchers, small enough for the X11 property.
    let (_, png) = PNGS[3];
    match image::load_from_memory_with_format(png, image::ImageFormat::Png) {
        Ok(image) => Some(Arc::new(image.into_rgba8())),
        Err(error) => {
            eprintln!("Cannot decode the embedded window icon: {error}");
            None
        }
    }
}

/// The window icon pixels for X11; `None` elsewhere, where the platform finds the icon itself.
#[cfg(not(target_os = "linux"))]
pub(crate) fn window_icon() -> Option<Arc<image::RgbaImage>> {
    None
}

/// Installs the icon and a desktop entry for the current user if they are missing.
///
/// Files that already exist are left alone, so an entry from `scripts/install-desktop.sh` or
/// a distribution package wins. Failures only cost the icon and are reported on stderr.
#[cfg(target_os = "linux")]
pub(crate) fn integrate() {
    if let Err(error) = try_integrate() {
        eprintln!("Cannot install the desktop entry and icon: {error}");
    }
}

/// Installs the icon and a desktop entry for the current user if they are missing.
#[cfg(not(target_os = "linux"))]
pub(crate) fn integrate() {}

#[cfg(target_os = "linux")]
fn try_integrate() -> std::io::Result<()> {
    use std::path::PathBuf;

    let data_home = match std::env::var_os("XDG_DATA_HOME").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => match std::env::var_os("HOME") {
            Some(home) => PathBuf::from(home).join(".local/share"),
            None => return Ok(()),
        },
    };

    let mut added_icon = false;
    for (pixels, png) in PNGS {
        let dir = data_home.join(format!("icons/hicolor/{pixels}x{pixels}/apps"));
        let path = dir.join(format!("{APP_ID}.png"));
        if !path.exists() {
            std::fs::create_dir_all(&dir)?;
            std::fs::write(&path, png)?;
            added_icon = true;
        }
    }
    if added_icon {
        // Icon theme caches are invalidated by the theme directory's modification time.
        let theme = std::fs::File::open(data_home.join("icons/hicolor"))?;
        theme.set_modified(std::time::SystemTime::now())?;
    }

    let applications = data_home.join("applications");
    let entry = applications.join(format!("{APP_ID}.desktop"));
    if !entry.exists() {
        let exe = std::env::current_exe()?;
        // Desktop entry Exec values quote arguments with double quotes and escape `"`, `` ` ``,
        // `$` and `\` inside them.
        let mut quoted = String::from("\"");
        for c in exe.to_string_lossy().chars() {
            if matches!(c, '"' | '`' | '$' | '\\') {
                quoted.push('\\');
            }
            quoted.push(c);
        }
        quoted.push('"');
        std::fs::create_dir_all(&applications)?;
        std::fs::write(
            &entry,
            format!(
                "[Desktop Entry]\n\
                 Type=Application\n\
                 Name=Margrete\n\
                 GenericName=Chart Editor\n\
                 Exec={quoted} %f\n\
                 Icon={APP_ID}\n\
                 Terminal=false\n\
                 Categories=AudioVideo;Audio;Utility;\n\
                 StartupWMClass={APP_ID}\n\
                 StartupNotify=true\n"
            ),
        )?;
    }
    Ok(())
}
