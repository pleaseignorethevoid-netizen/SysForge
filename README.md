# SysForge

All-in-one Windows 11 maintenance app in Rust (egui). One portable `.exe`, no installer.

| Section | What it does |
|---|---|
| Junk Cleaner | Temp files, Windows Update/Delivery Optimization caches, error reports, crash dumps, thumbnail & shader caches, browser caches (Chrome, Edge, Brave, Firefox), Recycle Bin. Scan → review → confirm. |
| Disk Usage | Drive space overview and drill-down of the largest folders. |
| Startup | Enable/disable startup programs using the same switch as Task Manager. |
| Game Boost | High-performance power plan + close chosen background apps; restores everything after. |
| Tweaks | 24 registry tweaks (privacy, Explorer, gaming, system). Each backs up the original value; Revert restores it exactly. |
| Maintenance | Restore point, SFC, DISM repair/cleanup, TRIM/defrag, chkdsk scan, DNS flush, network reset, icon cache, restart Explorer. |
| AI Assistant | Claude (`claude-opus-5-5`) with a snapshot of the PC's state; recommends tweaks as one-click Apply buttons. Needs an Anthropic API key (stored in Windows Credential Manager). |

Run normally for user-level features; click **Restart as admin** for system-wide ones.

Data lives in `%APPDATA%\SysForge` (tweak backups, boost state).

## Build

```powershell
cargo build --release
```

Output: `target\release\sysforge.exe`. Requires Rust (MSVC toolchain) and Visual Studio Build Tools with the C++ workload.

## Test

```powershell
cargo test --release
```
