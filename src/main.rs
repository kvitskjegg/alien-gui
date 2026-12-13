use slint::{ComponentHandle, Timer, TimerMode};
use std::{path::PathBuf, process::{Command, Stdio}, io::{BufRead, BufReader, Write}, time::{Duration, SystemTime, UNIX_EPOCH}, fs, thread};
slint::include_modules!();
fn config_dir() -> PathBuf { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")).join("alien-gui") }
fn data_dir() -> PathBuf { std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")).join("alien-gui") }
fn pick() -> Option<PathBuf> { rfd::FileDialog::new().add_filter("Packages", &["rpm", "deb", "tgz", "gz", "slp"]).pick_file() }
#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct Settings { format: i32, output: String, remember: bool, last: String, keep: bool }
fn settings() -> Settings { fs::read_to_string(config_dir().join("settings.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Settings { keep: true, ..Default::default() }) }
fn save_settings(u: &MainWindow) -> std::io::Result<()> { let old = settings(); let v = Settings { format: u.get_default_format(), output: u.get_default_output().to_string(), remember: u.get_remember_output(), last: if u.get_output_path().is_empty() { old.last } else { u.get_output_path().to_string() }, keep: u.get_default_keep() }; fs::create_dir_all(config_dir())?; fs::write(config_dir().join("settings.json"), serde_json::to_string_pretty(&v).map_err(std::io::Error::other)?) }
fn source_format(path: &str) -> i32 { let p = path.to_ascii_lowercase(); if p.ends_with(".rpm") { 0 } else if p.ends_with(".deb") { 1 } else if p.ends_with(".tgz") || p.ends_with(".tar.gz") { 2 } else { -1 } }
fn refresh_source(u: &MainWindow) { let n = source_format(u.get_package_path().as_str()); u.set_source_format(n); if n == u.get_format() { u.set_format(if n == 0 { 1 } else { 0 }); } u.set_success(false); u.set_failed(false); u.set_status("Ready".into()); }
fn load_history(u: &MainWindow) {
    let raw = fs::read_to_string(data_dir().join("history.txt")).unwrap_or_default();
    let rows: Vec<HistoryEntry> = raw.lines().rev().filter_map(|line| { let mut parts = line.splitn(4, " | "); let stamp = parts.next()?; let result = parts.next()?; let conversion = parts.next()?; let remainder = parts.next()?; let (folder, generated) = remainder.split_once(" | generated: ").unwrap_or((remainder, "")); let (source, target) = conversion.rsplit_once(" → ")?; let date = stamp.split_whitespace().next().and_then(|s| s.parse::<i64>().ok()).and_then(|n| chrono::DateTime::from_timestamp(n, 0)).map(|d| d.with_timezone(&chrono::Local).format("%d %b %Y · %H:%M").to_string()).unwrap_or_else(|| stamp.to_string()); let name = std::path::Path::new(source).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| source.to_string()); Some(HistoryEntry { date: date.into(), name: name.into(), folder: folder.into(), target: format!("{} → {}", match source_format(source) {0=>"RPM",1=>"DEB",2=>"TGZ",_=>"Package"}, target).into(), success: result == "Success", generated: generated.into() }) }).collect();
    u.set_history_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
}
fn record(line: &str) -> std::io::Result<()> { let dir = data_dir(); fs::create_dir_all(&dir)?; let mut f = fs::OpenOptions::new().create(true).append(true).open(dir.join("history.txt"))?; writeln!(f, "{line}") }
fn show_error(ui: &MainWindow, msg: &str) { ui.set_status(msg.into()); ui.set_failed(true); ui.set_success(false); }
fn available(cmd: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::env::var_os("PATH").map(|paths| std::env::split_paths(&paths).any(|p| fs::metadata(p.join(cmd)).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false))).unwrap_or(false)
}
fn requirements() -> String {
    [("alien", "Core"), ("fakeroot", "Core"), ("rpm", "RPM input"), ("rpm2cpio", "RPM input"), ("cpio", "RPM input"), ("rpmbuild", "RPM output"), ("dpkg-deb", "DEB input/output"), ("dpkg-buildpackage", "DEB output"), ("dh", "DEB output (debhelper)"), ("make", "DEB output"), ("tar", "TGZ"), ("gzip", "TGZ"), ("xdg-open", "Open folder / website")].iter().map(|(cmd, purpose)| format!("{}  {} — {}", if available(cmd) { "✓" } else { "Missing:" }, cmd, purpose)).collect::<Vec<_>>().join("\n")
}
fn missing_tools(source: i32, target: i32) -> Vec<&'static str> {
    let mut tools = vec!["alien", "fakeroot", "tar", "gzip"];
    if source == 0 { tools.extend(["rpm", "rpm2cpio", "cpio"]); }
    if source == 1 { tools.push("dpkg-deb"); }
    if target == 0 { tools.extend(["rpm", "rpmbuild"]); }
    if target == 1 { tools.extend(["dpkg-deb", "dpkg-buildpackage", "dh", "make"]); }
    tools.sort_unstable(); tools.dedup(); tools.into_iter().filter(|cmd| !available(cmd)).collect()
}
fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let theme = fs::read_to_string(config_dir().join("theme")).ok().and_then(|s| s.trim().parse::<i32>().ok()).filter(|n| (0..=3).contains(n)).unwrap_or(0);
    ui.global::<Theme>().set_index(theme);
    load_history(&ui);
    ui.set_requirements(requirements().into());
    let weak = ui.as_weak(); ui.on_refresh_requirements(move || { if let Some(u) = weak.upgrade() { u.set_requirements(requirements().into()); } });
    let cfg = settings(); ui.set_default_format(cfg.format.clamp(0,2)); ui.set_format(cfg.format.clamp(0,2)); ui.set_default_keep(cfg.keep); ui.set_keep_version(cfg.keep); ui.set_default_output(cfg.output.clone().into()); ui.set_remember_output(cfg.remember); ui.set_output_path(if cfg.remember && !cfg.last.is_empty() { cfg.last } else { cfg.output }.into());
    let weak = ui.as_weak(); ui.on_source_changed(move || { if let Some(u) = weak.upgrade() { refresh_source(&u); } });
    let weak = ui.as_weak(); ui.on_save_defaults(move || { if let Some(u) = weak.upgrade() { match save_settings(&u) { Ok(()) => u.set_status("Settings saved".into()), Err(e) => show_error(&u, &e.to_string()) } } });
    let weak = ui.as_weak(); ui.on_choose_default(move || { if let (Some(u), Some(p)) = (weak.upgrade(), rfd::FileDialog::new().pick_folder()) { u.set_default_output(p.to_string_lossy().as_ref().into()); } });
    let weak = ui.as_weak(); ui.on_clear_history(move || { if let Some(u) = weak.upgrade() { match fs::remove_file(data_dir().join("history.txt")) { Ok(()) => load_history(&u), Err(e) if e.kind() == std::io::ErrorKind::NotFound => load_history(&u), Err(e) => show_error(&u, &e.to_string()) } } });
    ui.on_open_folder(move |folder| { let _ = Command::new("xdg-open").arg(folder.as_str()).spawn(); });
    ui.on_website(move || { let _ = Command::new("xdg-open").arg("https://linuxdesktoptools.rf.gd").spawn(); });
    ui.set_version(Command::new("alien").arg("--version").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_else(|_| "Alien not found".into()).into());
    let timer = Timer::default(); let weak = ui.as_weak(); let mut frame = 0usize;
    timer.start(TimerMode::Repeated, Duration::from_millis(130), move || { if let Some(u) = weak.upgrade() { if u.get_busy() { u.set_activity(["◐", "◓", "◑", "◒"][frame % 4].into()); frame = frame.wrapping_add(1); } } });
    let weak = ui.as_weak(); ui.on_browse_package(move || { if let (Some(u), Some(p)) = (weak.upgrade(), pick()) { u.set_package_path(p.to_string_lossy().as_ref().into()); if u.get_output_path().is_empty() || (!u.get_remember_output() && u.get_default_output().is_empty()) { if let Some(parent) = p.parent() { u.set_output_path(parent.to_string_lossy().as_ref().into()); } } refresh_source(&u); } });
    let weak = ui.as_weak(); ui.on_browse_output(move || { if let (Some(u), Some(p)) = (weak.upgrade(), rfd::FileDialog::new().pick_folder()) { u.set_output_path(p.to_string_lossy().as_ref().into()); u.set_success(false); } });
    let weak = ui.as_weak(); ui.on_browse_info(move || { if let (Some(u), Some(p)) = (weak.upgrade(), pick()) { u.set_info_path(p.to_string_lossy().as_ref().into()); } });
    let weak = ui.as_weak(); ui.on_save_theme(move |n| { if let Err(e) = fs::create_dir_all(config_dir()).and_then(|_| fs::write(config_dir().join("theme"), n.to_string())) { if let Some(u) = weak.upgrade() { show_error(&u, &format!("Cannot save theme: {e}")); } } });
    let weak = ui.as_weak(); ui.on_open_output(move || { if let Some(u) = weak.upgrade() { if let Err(e) = Command::new("xdg-open").arg(u.get_output_path().as_str()).spawn() { show_error(&u, &e.to_string()); } } });
    let weak = ui.as_weak(); ui.on_convert(move || {
        let Some(u) = weak.upgrade() else { return }; if u.get_busy() { return; }
        let source = match fs::canonicalize(u.get_package_path().as_str()) { Ok(p) if p.is_file() => p, _ => { show_error(&u, "Select a valid package file."); return; } };
        let dest = match fs::canonicalize(u.get_output_path().as_str()) { Ok(p) if p.is_dir() => p, _ => { show_error(&u, "Select a valid output directory."); return; } };
        let (flag, target) = match u.get_format() { 1 => ("--to-deb", "DEB"), 2 => ("--to-tgz", "TGZ"), _ => ("--to-rpm", "RPM") };
        if source_format(source.to_string_lossy().as_ref()) == u.get_format() { show_error(&u, "Choose a different target format."); return; }
        let missing = missing_tools(source_format(source.to_string_lossy().as_ref()), u.get_format());
        if !missing.is_empty() {
            let message = format!("Missing required tools: {}", missing.join(", "));
            show_error(&u, &message);
            u.set_log(format!("{message}\nInstall the missing tools using your package manager.\nFor dh: sudo zypper in debhelper\nSee About → System requirements.").into());
            u.set_requirements(requirements().into()); return;
        }
        let _ = save_settings(&u);
        let mut args = vec![flag]; if u.get_keep_version() { args.push("--keep-version"); } if u.get_scripts() { args.push("--scripts"); } if u.get_verbose() { args.push("--verbose"); }
        u.set_busy(true); u.set_success(false); u.set_failed(false); u.set_log("".into()); u.set_status("Converting package…".into());
        let w = weak.clone(); thread::spawn(move || {
            let generated = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
            let result = Command::new("fakeroot").arg("alien").args(args).arg(&source).current_dir(&dest).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
            let (ok, message) = match result { Ok(mut child) => {
                let mut readers = Vec::new();
                fn stream<R: std::io::Read + Send + 'static>(r: R, w: slint::Weak<MainWindow>, generated: std::sync::Arc<std::sync::Mutex<Vec<String>>>) -> thread::JoinHandle<()> { thread::spawn(move || { for line in BufReader::new(r).split(b'\n').map_while(Result::ok) { let line = String::from_utf8_lossy(&line).into_owned(); if let Some(name) = line.trim().strip_suffix(" generated") { if let Ok(mut names) = generated.lock() { names.push(name.to_owned()); } } let _ = w.upgrade_in_event_loop(move |u| { let mut log = u.get_log().to_string(); log.push_str(&line); log.push('\n'); u.set_log(log.into()); }); } }) }
                if let Some(r) = child.stdout.take() { readers.push(stream(r, w.clone(), generated.clone())); } if let Some(r) = child.stderr.take() { readers.push(stream(r, w.clone(), generated.clone())); }
                let status = child.wait(); for r in readers { let _ = r.join(); }
                match status { Ok(s) if s.success() => (true, format!("Package successfully converted to {target}.")), Ok(s) => (false, format!("Conversion failed ({s}). See log.")), Err(e) => (false, format!("Conversion failed: {e}")) }
            }, Err(e) => (false, format!("Cannot start fakeroot / alien: {e}")) };
            let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            let entry = format!("{ts} (Unix time) | {} | {} → {target} | {}", if ok { "Success" } else { "Failed" }, source.display(), dest.display());
            let names = if ok { generated.lock().map(|n| n.join(", ")).unwrap_or_default() } else { String::new() };
            let entry = if names.is_empty() { entry } else { format!("{entry} | generated: {names}") };
            let saved = record(&entry);
            let _ = w.upgrade_in_event_loop(move |u| { u.set_busy(false); u.set_success(ok); u.set_failed(!ok); load_history(&u); u.set_status(match saved { Ok(()) => message, Err(e) => format!("{message} History not saved: {e}") }.into()); });
        });
    });
    let weak = ui.as_weak(); ui.on_inspect(move || { let Some(u) = weak.upgrade() else { return }; if u.get_busy() { return; } let p = match fs::canonicalize(u.get_info_path().as_str()) { Ok(p) if p.is_file() => p, _ => { u.set_info("Select a valid file.".into()); return; } }; u.set_busy(true); u.set_success(false); u.set_failed(false); u.set_status("Inspecting package…".into()); let w = weak.clone(); thread::spawn(move || { let name = p.to_string_lossy(); let result = if name.ends_with(".deb") { Command::new("dpkg-deb").arg("-I").arg(&p).output() } else if name.ends_with(".rpm") { Command::new("rpm").arg("-qip").arg(&p).output() } else if name.ends_with(".tgz") || name.ends_with(".tar.gz") { Command::new("tar").arg("-tzf").arg(&p).output() } else { Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Unsupported package format")) }; let (ok, text) = match result { Ok(o) => (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))), Err(e) => (false, e.to_string()) }; let _ = w.upgrade_in_event_loop(move |u| { u.set_info(text.into()); u.set_busy(false); u.set_status(if ok { "Package information loaded" } else { "Inspection failed" }.into()); }); }); });
    ui.run()
}
