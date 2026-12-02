# System Patterns
## Modules (src/)
| File | Role |
|---|---|
| main.rs | egui app shell, pages, action wiring |
| cleaner.rs | 33 junk categories, close-app guard, never-clean list |
| disk.rs | drives, largest files/folders, types, dupes, empty dirs, dev junk |
| startup.rs | startup apps, scheduled tasks, services (backup/restore), security check |
| boost.rs | power overlay/plan, priority + QoS, close/slow bg apps, GPU pref |
| tweaks.rs | ~49 registry tweaks w/ exact revert, maintenance tasks, MYTHS |
| assistant.rs | Claude API assistant |
| jarvis.rs | offline llama-cpp-2 assistant (Qwen3-4B-Instruct-2507 Q4_K_M) |
| win.rs | Win32 FFI: memory, uptime, EcoQoS, priority, power overlay |
| util.rs | shared helpers |
## Key decisions
- Backup-before-change everywhere; revert restores exact original.
- Deletes via `trash` crate (Recycle Bin).
- Jarvis model: downloaded on first use, pinned commit, resumable, SHA-256 verified; KV cache reused across turns.
- llama-cpp-2 pinned `=0.1.161`, `default-features=false, features=["openmp"]` (the "common" lib OOMs MSBuild).
