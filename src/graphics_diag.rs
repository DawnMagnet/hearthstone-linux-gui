//! Launch-time graphics and GPU diagnostics for bug reports.
//!
//! Everything is read from the environment, `options.txt`, and Linux sysfs.
//! Missing files or variables become `<unset>` / `<unavailable>` instead of
//! errors, and no external programs are started.

use crate::{game_options, host_env};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tracing::info;

const UNSET: &str = "<unset>";
const UNAVAILABLE: &str = "<unavailable>";

/// Environment variables that affect GPU selection, GL/Vulkan drivers, or
/// the Unity player's windowing path.
const GRAPHICS_ENV_VARS: &[&str] = &[
    "DRI_PRIME",
    "__NV_PRIME_RENDER_OFFLOAD",
    "__GLX_VENDOR_LIBRARY_NAME",
    "__VK_LAYER_NV_optimus",
    "MESA_LOADER_DRIVER_OVERRIDE",
    "mesa_glthread",
    "vblank_mode",
    "__GL_SYNC_TO_VBLANK",
    "MESA_VK_WSI_PRESENT_MODE",
    "SDL_VIDEODRIVER",
    "LIBGL_ALWAYS_SOFTWARE",
    "LIBGL_DRIVERS_PATH",
    "__EGL_VENDOR_LIBRARY_DIRS",
    "MESA_GL_VERSION_OVERRIDE",
    "MESA_GLSL_VERSION_OVERRIDE",
    "VK_ICD_FILENAMES",
    "GAMESCOPE_WAYLAND_DISPLAY",
];

const OPTIONS_KEYS: &[&str] = &[
    "graphicsquality",
    "vsync",
    "graphicswidth",
    "graphicsheight",
    "graphicsfullscreen",
    "targetframerate",
];

/// Values the launcher already knows at the moment it starts the game.
pub struct LaunchContext<'a> {
    pub use_discrete_gpu: bool,
    pub use_gamemode: bool,
    pub use_mangohud: bool,
    pub wrappers: &'a [String],
    pub runtime_runner: Option<&'a Path>,
    pub graphics_env: &'a [(&'static str, std::ffi::OsString)],
}

/// Collects diagnostics from the live system and writes one structured block
/// to the launcher log.
pub fn log_launch(context: &LaunchContext<'_>) {
    let report = collect(
        context,
        Path::new("/sys/class/drm"),
        Path::new("/proc/driver/nvidia/gpus"),
    );
    info!("graphics diagnostics\n{report}");
}

fn collect(context: &LaunchContext<'_>, drm_root: &Path, nvidia_root: &Path) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut lines = Vec::new();
    lines.push("=== Hearthstone graphics diagnostics ===".into());
    lines.push("[session]".into());
    push_kv(&mut lines, "session_type", env_display("XDG_SESSION_TYPE"));
    push_kv(&mut lines, "desktop", env_display("XDG_CURRENT_DESKTOP"));
    push_kv(
        &mut lines,
        "session_desktop",
        env_display("XDG_SESSION_DESKTOP"),
    );
    push_kv(
        &mut lines,
        "wayland_display",
        env_display("WAYLAND_DISPLAY"),
    );
    push_kv(&mut lines, "display", env_display("DISPLAY"));
    push_kv(
        &mut lines,
        "gamescope",
        if gamescope_detected(env_value) {
            "yes".into()
        } else {
            "no".into()
        },
    );
    push_kv(&mut lines, "discrete_gpu", yes_no(context.use_discrete_gpu));
    push_kv(
        &mut lines,
        "gamemode_configured",
        yes_no(context.use_gamemode),
    );
    push_kv(
        &mut lines,
        "mangohud_configured",
        yes_no(context.use_mangohud),
    );
    push_kv(
        &mut lines,
        "wrappers",
        if context.wrappers.is_empty() {
            "none".into()
        } else {
            context.wrappers.join(", ")
        },
    );
    push_kv(
        &mut lines,
        "runtime_runner",
        context
            .runtime_runner
            .map(|path| shown_path(path, home.as_deref()))
            .unwrap_or_else(|| "none".into()),
    );

    lines.push("[gpus]".into());
    let gpus = read_gpus(drm_root, nvidia_root);
    if gpus.is_empty() {
        lines.push("  <none found>".into());
    } else {
        for gpu in gpus {
            lines.push(format!("  {}", gpu.format_line()));
        }
    }

    lines.push("[environment]".into());
    for name in GRAPHICS_ENV_VARS {
        push_kv(
            &mut lines,
            name,
            effective_env(name, context.graphics_env)
                .map(|value| redact_home(&value, home.as_deref()))
                .unwrap_or_else(|| UNSET.into()),
        );
    }

    lines.push("[options.txt]".into());
    match game_options::options_path() {
        Some(path) => {
            push_kv(&mut lines, "path", shown_path(&path, home.as_deref()));
            match game_options::GameOptions::load(&path) {
                Ok(options) => {
                    for key in OPTIONS_KEYS {
                        push_kv(&mut lines, key, option_display(&options, key));
                    }
                }
                Err(_) => push_kv(&mut lines, "status", "unreadable".into()),
            }
        }
        None => push_kv(&mut lines, "path", UNAVAILABLE.into()),
    }

    lines.push("=== end graphics diagnostics ===".into());
    lines.join("\n")
}

fn push_kv(lines: &mut Vec<String>, key: &str, value: String) {
    lines.push(format!("  {key:<28} {value}"));
}

fn yes_no(value: bool) -> String {
    if value { "yes" } else { "no" }.into()
}

fn env_display(name: &str) -> String {
    env_value(name).unwrap_or_else(|| UNSET.into())
}

fn env_value(name: &str) -> Option<String> {
    host_env::host_var(name)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_string_lossy().into_owned())
}

fn effective_env(
    name: &str,
    graphics_env: &[(&'static str, std::ffi::OsString)],
) -> Option<String> {
    graphics_env
        .iter()
        .rev()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_string_lossy().into_owned())
        .filter(|value| !value.is_empty())
        .or_else(|| env_value(name))
}

fn gamescope_detected(get: impl Fn(&str) -> Option<String>) -> bool {
    if get("GAMESCOPE_WAYLAND_DISPLAY").is_some() {
        return true;
    }
    [
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_DESKTOP",
        "XDG_SESSION_TYPE",
    ]
    .into_iter()
    .filter_map(get)
    .any(|value| value.to_ascii_lowercase().contains("gamescope"))
}

fn option_display(options: &game_options::GameOptions, key: &str) -> String {
    match (key, options.get(key)) {
        ("graphicsquality", Some(value)) => match options.quality() {
            Some(game_options::Quality::Low) => format!("{value} (Low)"),
            Some(game_options::Quality::Medium) => format!("{value} (Medium)"),
            Some(game_options::Quality::High) => format!("{value} (High)"),
            None => value.to_string(),
        },
        ("vsync", _) => {
            if options.vsync() {
                options
                    .get("vsync")
                    .map(|value| format!("{value} (on)"))
                    .unwrap_or_else(|| "default (on)".into())
            } else {
                format!("{} (off)", options.get("vsync").unwrap_or("0"))
            }
        }
        (_, Some(value)) => value.to_string(),
        (_, None) => UNSET.into(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GpuCard {
    card: String,
    vendor_id: Option<String>,
    device_id: Option<String>,
    vendor_name: String,
    driver: Option<String>,
    boot_vga: Option<String>,
    pci_slot: Option<String>,
    name: Option<String>,
}

impl GpuCard {
    fn format_line(&self) -> String {
        let vendor_id = self.vendor_id.as_deref().unwrap_or("????");
        let device_id = self.device_id.as_deref().unwrap_or("????");
        let mut line = format!(
            "{:<6} {:<7} {vendor_id}:{device_id}  driver={}  boot_vga={}  pci={}",
            self.card,
            self.vendor_name,
            self.driver.as_deref().unwrap_or(UNSET),
            self.boot_vga.as_deref().unwrap_or(UNSET),
            self.pci_slot.as_deref().unwrap_or(UNSET),
        );
        if let Some(name) = &self.name {
            line.push_str("  name=");
            line.push_str(name);
        }
        line
    }
}

fn read_gpus(drm_root: &Path, nvidia_root: &Path) -> Vec<GpuCard> {
    let Ok(entries) = fs::read_dir(drm_root) else {
        return Vec::new();
    };
    let nvidia = read_nvidia_models(nvidia_root);
    let mut cards: Vec<GpuCard> = entries
        .flatten()
        .filter_map(|entry| {
            let card = entry.file_name().to_string_lossy().into_owned();
            if !is_drm_card(&card) {
                return None;
            }
            Some(read_gpu_card(&card, &entry.path().join("device"), &nvidia))
        })
        .collect();
    cards.sort_by(|left, right| left.card.cmp(&right.card));
    cards
}

fn is_drm_card(name: &str) -> bool {
    name.strip_prefix("card")
        .is_some_and(|digits| !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit()))
}

fn read_gpu_card(card: &str, device: &Path, nvidia: &[(String, String)]) -> GpuCard {
    let uevent = read_trimmed(&device.join("uevent")).unwrap_or_default();
    let vendor_id = read_hex_id(&device.join("vendor")).or_else(|| {
        uevent_field(&uevent, "PCI_ID")
            .and_then(|id| id.split_once(':').map(|(v, _)| normalize_hex_id(v)))
    });
    let device_id = read_hex_id(&device.join("device")).or_else(|| {
        uevent_field(&uevent, "PCI_ID")
            .and_then(|id| id.split_once(':').map(|(_, d)| normalize_hex_id(d)))
    });
    let driver = read_driver_name(device).or_else(|| uevent_field(&uevent, "DRIVER"));
    let pci_slot = uevent_field(&uevent, "PCI_SLOT_NAME").or_else(|| pci_slot_from_path(device));
    let name = pci_slot
        .as_ref()
        .and_then(|slot| {
            nvidia
                .iter()
                .find(|(bus, _)| bus.eq_ignore_ascii_case(slot))
                .map(|(_, model)| model.clone())
        })
        .or_else(|| read_trimmed(&device.join("label")));
    GpuCard {
        card: card.to_string(),
        vendor_name: vendor_name(vendor_id.as_deref()).into(),
        vendor_id,
        device_id,
        driver,
        boot_vga: read_trimmed(&device.join("boot_vga")),
        pci_slot,
        name,
    }
}

fn read_driver_name(device: &Path) -> Option<String> {
    fs::read_link(device.join("driver"))
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .filter(|name| !name.is_empty())
}

fn pci_slot_from_path(device: &Path) -> Option<String> {
    fs::canonicalize(device).ok().and_then(|path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.contains(':'))
    })
}

fn read_nvidia_models(root: &Path) -> Vec<(String, String)> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let text = fs::read_to_string(entry.path().join("information")).ok()?;
            let model = nvidia_information_field(&text, "Model")?;
            let bus = nvidia_information_field(&text, "Bus Location")
                .unwrap_or_else(|| entry.file_name().to_string_lossy().into_owned());
            Some((bus, model))
        })
        .collect()
}

fn nvidia_information_field(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == key)
            .then(|| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

fn uevent_field(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        (name == key)
            .then(|| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

fn read_hex_id(path: &Path) -> Option<String> {
    read_trimmed(path).map(|value| normalize_hex_id(&value))
}

fn normalize_hex_id(value: &str) -> String {
    value
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .to_ascii_lowercase()
}

fn vendor_name(vendor_id: Option<&str>) -> &'static str {
    match vendor_id.map(normalize_hex_id).as_deref() {
        Some("1002") => "AMD",
        Some("10de") => "NVIDIA",
        Some("8086") => "Intel",
        Some("1af4") => "Red Hat",
        Some("1234") => "QEMU",
        Some("1414") => "Microsoft",
        Some(_) => "unknown",
        None => "unknown",
    }
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn shown_path(path: &Path, home: Option<&Path>) -> String {
    match home.filter(|home| !home.as_os_str().is_empty()) {
        Some(home) => match path.strip_prefix(home) {
            Ok(rest) => Path::new("~").join(rest).display().to_string(),
            Err(_) => path.display().to_string(),
        },
        None => path.display().to_string(),
    }
}

fn redact_home(value: &str, home: Option<&Path>) -> String {
    let Some(home) = home.filter(|home| !home.as_os_str().is_empty()) else {
        return value.to_string();
    };
    let home = home.to_string_lossy();
    if home.is_empty() {
        return value.to_string();
    }
    value.replace(home.as_ref(), "~")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn write(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn empty_context<'a>(
        graphics_env: &'a [(&'static str, std::ffi::OsString)],
    ) -> LaunchContext<'a> {
        LaunchContext {
            use_discrete_gpu: false,
            use_gamemode: false,
            use_mangohud: false,
            wrappers: &[],
            runtime_runner: None,
            graphics_env,
        }
    }

    #[test]
    fn vendor_ids_map_to_human_names() {
        assert_eq!(vendor_name(Some("0x1002")), "AMD");
        assert_eq!(vendor_name(Some("10DE")), "NVIDIA");
        assert_eq!(vendor_name(Some("8086")), "Intel");
        assert_eq!(vendor_name(Some("abcd")), "unknown");
        assert_eq!(vendor_name(None), "unknown");
    }

    #[test]
    fn drm_card_names_skip_connectors() {
        assert!(is_drm_card("card0"));
        assert!(is_drm_card("card12"));
        assert!(!is_drm_card("card0-HDMI-A-1"));
        assert!(!is_drm_card("renderD128"));
        assert!(!is_drm_card("card"));
    }

    #[test]
    fn parses_uevent_and_nvidia_information() {
        let uevent = "DRIVER=amdgpu\nPCI_ID=1002:744C\nPCI_SLOT_NAME=0000:03:00.0\n";
        assert_eq!(uevent_field(uevent, "DRIVER").as_deref(), Some("amdgpu"));
        assert_eq!(
            uevent_field(uevent, "PCI_SLOT_NAME").as_deref(),
            Some("0000:03:00.0")
        );
        assert_eq!(uevent_field(uevent, "MISSING"), None);

        let info = "Model:           NVIDIA GeForce RTX 3050 Ti Laptop GPU\n\
                    GPU UUID:        GPU-secret-uuid\n\
                    Bus Location:    0000:01:00.0\n";
        assert_eq!(
            nvidia_information_field(info, "Model").as_deref(),
            Some("NVIDIA GeForce RTX 3050 Ti Laptop GPU")
        );
        assert_eq!(
            nvidia_information_field(info, "Bus Location").as_deref(),
            Some("0000:01:00.0")
        );
    }

    #[test]
    fn reads_fake_sysfs_and_skips_missing_files() {
        let temp = tempfile::tempdir().unwrap();
        let drm = temp.path().join("drm");
        let nvidia = temp.path().join("nvidia");

        let amd = drm.join("card0/device");
        write(&amd.join("vendor"), "0x1002\n");
        write(&amd.join("device"), "0x744c\n");
        write(&amd.join("boot_vga"), "1\n");
        write(
            &amd.join("uevent"),
            "DRIVER=amdgpu\nPCI_ID=1002:744C\nPCI_SLOT_NAME=0000:03:00.0\n",
        );
        fs::create_dir_all(temp.path().join("drivers/amdgpu")).unwrap();
        symlink(temp.path().join("drivers/amdgpu"), amd.join("driver")).unwrap();

        let nv = drm.join("card1/device");
        write(&nv.join("vendor"), "0x10de\n");
        write(&nv.join("device"), "0x25a0\n");
        write(
            &nv.join("uevent"),
            "DRIVER=nvidia\nPCI_SLOT_NAME=0000:01:00.0\n",
        );
        fs::create_dir_all(drm.join("card1-HDMI-A-1")).unwrap();

        write(
            &nvidia.join("0000:01:00.0/information"),
            "Model:           NVIDIA GeForce RTX 3050 Ti Laptop GPU\n\
             GPU UUID:        GPU-secret-uuid\n\
             Bus Location:    0000:01:00.0\n",
        );

        let gpus = read_gpus(&drm, &nvidia);
        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus[0].vendor_name, "AMD");
        assert_eq!(gpus[0].driver.as_deref(), Some("amdgpu"));
        assert_eq!(gpus[0].boot_vga.as_deref(), Some("1"));
        assert_eq!(gpus[0].pci_slot.as_deref(), Some("0000:03:00.0"));
        assert_eq!(gpus[1].vendor_name, "NVIDIA");
        assert_eq!(
            gpus[1].name.as_deref(),
            Some("NVIDIA GeForce RTX 3050 Ti Laptop GPU")
        );
        assert!(!gpus[1].format_line().contains("GPU-secret-uuid"));

        assert!(read_gpus(&temp.path().join("missing"), &nvidia).is_empty());
    }

    #[test]
    fn gamescope_is_detected_from_environment() {
        assert!(gamescope_detected(|name| {
            (name == "GAMESCOPE_WAYLAND_DISPLAY").then(|| "gamescope-0".into())
        }));
        assert!(gamescope_detected(|name| {
            (name == "XDG_CURRENT_DESKTOP").then(|| "gamescope".into())
        }));
        assert!(!gamescope_detected(|name| {
            (name == "XDG_CURRENT_DESKTOP").then(|| "Hyprland".into())
        }));
    }

    #[test]
    fn launcher_graphics_env_overrides_inherited_values() {
        let graphics_env = [("DRI_PRIME", "1".into())];
        assert_eq!(
            effective_env("DRI_PRIME", &graphics_env).as_deref(),
            Some("1")
        );
    }

    #[test]
    fn formats_a_pasteable_report_from_fake_hardware() {
        let temp = tempfile::tempdir().unwrap();
        let drm = temp.path().join("drm");
        write(&drm.join("card0/device/vendor"), "0x1002\n");
        write(&drm.join("card0/device/device"), "0x1681\n");
        write(&drm.join("card0/device/boot_vga"), "1\n");
        write(
            &drm.join("card0/device/uevent"),
            "DRIVER=amdgpu\nPCI_SLOT_NAME=0000:03:00.0\n",
        );

        let wrappers = ["gamemoderun".into()];
        let graphics_env = [
            ("DRI_PRIME", "1".into()),
            ("__GLX_VENDOR_LIBRARY_NAME", "nvidia".into()),
        ];
        let context = LaunchContext {
            use_discrete_gpu: true,
            use_gamemode: true,
            use_mangohud: false,
            wrappers: &wrappers,
            runtime_runner: None,
            graphics_env: &graphics_env,
        };
        let report = collect(&context, &drm, &temp.path().join("nvidia"));
        assert!(report.starts_with("=== Hearthstone graphics diagnostics ==="));
        assert!(report.contains("[session]"));
        assert!(report.contains("[gpus]"));
        assert!(report.contains("AMD"));
        assert!(report.contains("1002:1681"));
        assert!(report.contains("[environment]"));
        assert!(report.contains("DRI_PRIME"));
        assert!(report.contains("[options.txt]"));
        assert!(report.contains("=== end graphics diagnostics ==="));
        assert!(report.contains("discrete_gpu"));
        assert!(report.contains("gamemoderun"));
        let empty = collect(
            &empty_context(&[]),
            &temp.path().join("missing-drm"),
            &temp.path().join("missing-nvidia"),
        );
        assert!(empty.contains("<none found>"));
    }

    #[test]
    fn home_directory_is_redacted_in_paths_and_env_values() {
        let home = Path::new("/home/alice");
        assert_eq!(
            shown_path(
                Path::new("/home/alice/Library/Preferences/Blizzard/Hearthstone/options.txt"),
                Some(home)
            ),
            "~/Library/Preferences/Blizzard/Hearthstone/options.txt"
        );
        assert_eq!(
            redact_home("/home/alice/.local/share/gl:/usr/lib", Some(home)),
            "~/.local/share/gl:/usr/lib"
        );
    }
}
