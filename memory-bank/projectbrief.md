# Project Brief
## Goal
SysForge: all-in-one Windows 11 maintenance app in Rust (egui). One portable `.exe`, no installer.

## Core Requirements
- Junk cleaner, disk usage, startup manager, game boost, registry tweaks, maintenance tasks.
- Every change reversible (tweak backups, service backups, boost restore, deletes → Recycle Bin).
- Two AI assistants: Claude (cloud, API key in Credential Manager) and Jarvis (offline, local LLM).

## Scope / Non-goals
- Windows 11 only. No installer. No "myth" tweaks (see `MYTHS` in tweaks.rs).
