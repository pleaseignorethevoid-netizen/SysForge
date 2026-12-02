//! Shared helpers: paths, elevation, running commands, file walking, formatting.

use std::io::Read;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

pub fn env_path(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from)
}

pub fn windir() -> PathBuf {
    env_path("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
}

/// %APPDATA%\SysForge, created on demand. Holds settings, tweak backups and boost state.
pub fn app_data_dir() -> PathBuf {
    let dir = env_path("APPDATA")
        .unwrap_or_else(|| PathBuf::from("."))
        .join("SysForge");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn load_json<T: serde::de::DeserializeOwned + Default>(file: &str) -> T {
    std::fs::read_to_string(app_data_dir().join(file))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_json<T: serde::Serialize>(file: &str, value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let path = app_data_dir().join(file);
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

/// True when the process can write to HKLM\SOFTWARE, i.e. it is running elevated.
pub fn is_elevated() -> bool {
    use winreg::{enums::*, RegKey};
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags("SOFTWARE", KEY_WRITE)
        .is_ok()
}

/// Starts a new elevated copy of this exe (UAC prompt) and exits the current one.
pub fn relaunch_as_admin() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.display().to_string().replace('\'', "''");
    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Start-Process -FilePath '{exe}' -Verb RunAs"),
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        std::process::exit(0);
    }
    Err("Elevation was cancelled.".into())
}

/// Decodes console output that may be UTF-16LE (sfc, DISM) or ANSI/UTF-8.
pub struct OutputDecoder {
    utf16: Option<bool>,
    pending: Vec<u8>,
}

impl OutputDecoder {
    pub fn new() -> Self {
        Self { utf16: None, pending: Vec::new() }
    }

    pub fn push(&mut self, chunk: &[u8]) -> String {
        self.pending.extend_from_slice(chunk);
        let utf16 = *self.utf16.get_or_insert_with(|| {
            let odd = self.pending.iter().skip(1).step_by(2);
            let total = self.pending.len() / 2;
            total >= 2 && odd.filter(|b| **b == 0).count() * 2 > total
        });
        let text = if utf16 {
            let even = self.pending.len() & !1;
            let units: Vec<u16> = self.pending[..even]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            self.pending.drain(..even);
            String::from_utf16_lossy(&units)
        } else {
            let t = String::from_utf8_lossy(&self.pending).into_owned();
            self.pending.clear();
            t
        };
        text.replace('\0', "")
    }
}

/// Cleans carriage-return progress lines ("10%\r20%\r") down to their final state.
pub fn tidy_console_text(s: &str) -> String {
    s.replace("\r\n", "\n")
        .split('\n')
        .map(|line| line.rsplit('\r').find(|p| !p.trim().is_empty()).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Runs a command line through cmd.exe with no window, streaming output to `on_text`.
/// Returns whether the process exited successfully.
pub fn run_streaming(cmdline: &str, mut on_text: impl FnMut(&str)) -> bool {
    let child = Command::new("cmd")
        .arg("/c")
        .raw_arg(cmdline)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            on_text(&format!("Failed to start: {e}\n"));
            return false;
        }
    };
    let mut stderr = child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(s) = stderr.as_mut() {
            let _ = s.read_to_end(&mut buf);
        }
        buf
    });
    if let Some(mut out) = child.stdout.take() {
        let mut dec = OutputDecoder::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = out.read(&mut buf) {
            if n == 0 {
                break;
            }
            let text = dec.push(&buf[..n]);
            if !text.is_empty() {
                on_text(&text);
            }
        }
    }
    let err = err_thread.join().unwrap_or_default();
    if !err.is_empty() {
        on_text(&OutputDecoder::new().push(&err));
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

/// Runs a program with arguments, no window, and returns (success, decoded stdout+stderr).
pub fn run_capture(program: &str, args: &[&str]) -> (bool, String) {
    match Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let mut text = OutputDecoder::new().push(&out.stdout);
            text.push_str(&OutputDecoder::new().push(&out.stderr));
            (out.status.success(), tidy_console_text(&text))
        }
        Err(e) => (false, e.to_string()),
    }
}

pub fn powershell(script: &str) -> (bool, String) {
    run_capture(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
}

pub fn is_reparse_point(md: &std::fs::Metadata) -> bool {
    md.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// Walks every file under `root` without following symlinks or junctions.
pub fn walk_files(root: &Path, recursive: bool, mut f: impl FnMut(PathBuf, &std::fs::Metadata)) {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for entry in rd.flatten() {
            let Ok(md) = entry.metadata() else { continue };
            if is_reparse_point(&md) {
                continue;
            }
            if md.is_dir() {
                if recursive {
                    stack.push(entry.path());
                }
            } else {
                f(entry.path(), &md);
            }
        }
    }
}

/// Removes empty directories below `root` (never `root` itself). Skips junctions.
pub fn remove_empty_dirs(root: &Path) {
    fn visit(dir: &Path) -> bool {
        let Ok(rd) = std::fs::read_dir(dir) else { return false };
        let mut empty = true;
        for entry in rd.flatten() {
            let Ok(md) = entry.metadata() else {
                empty = false;
                continue;
            };
            if md.is_dir() && !is_reparse_point(&md) {
                let p = entry.path();
                if visit(&p) && std::fs::remove_dir(&p).is_ok() {
                    continue;
                }
            }
            empty = false;
        }
        empty
    }
    visit(root);
}

pub fn format_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b} B")
    } else {
        format!("{v:.1} {}", UNITS[i])
    }
}

pub fn open_in_explorer(path: &Path, select: bool) {
    let mut cmd = Command::new("explorer.exe");
    if select {
        cmd.raw_arg(format!("/select,\"{}\"", path.display()));
    } else {
        cmd.arg(path);
    }
    let _ = cmd.spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_utf16_and_progress() {
        let bytes: Vec<u8> = "Verify 10%\rVerify 100%\r\nDone\r\n".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let text = OutputDecoder::new().push(&bytes);
        assert_eq!(tidy_console_text(&text), "Verify 100%\nDone\n");
        assert_eq!(OutputDecoder::new().push(b"plain ascii"), "plain ascii");
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024 * 1024), "5.0 GB");
    }
}
