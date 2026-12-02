# SysForge v2: handoff notes

Start here if a new session picks this up.

## Done
- **Research:** `reports/SysForge features and local AI.md`, with notes in `research_notes/`.
- **Jarvis** (`src/jarvis.rs`): offline AI assistant using llama-cpp-2 =0.1.161 and the Qwen3-4B-Instruct-2507 Q4_K_M model.
  - Downloads on first use, pinned to a commit, with resume and a SHA-256 check.
  - Reuses its memory of earlier turns, so follow-up messages are faster.
  - Shows `[[tweak:id]]`, `[[task:id]]` and `[[page:id]]` buttons in its answers.
- **`src/win.rs`:** FFI for memory, uptime, EcoQoS, process priority and the power-mode overlay.
- **Cleaner:** 33 categories (Apps & games, Developer), a "close the app first" guard, a Windows.old banner and a "never clean" panel.
- **Disk:** largest files, file types, duplicates, empty folders and developer junk. Deletes go to the Recycle Bin via the `trash` crate.
- **Startup:** tabs for Scheduled tasks, Services (with backup and restore) and a Security check, plus a Publisher column.
- **Boost:** power overlay first, falling back to a power plan. Game gets high priority and HighQoS; background apps can be slowed (EcoQoS) or closed. Also per-game GPU preference and a status panel.
- **Tweaks:** about 25 added (AI features, Windows Update, Security), plus a `MYTHS` list.

- **Wired up:** main.rs (Jarvis page and actions), the MYTHS panel. The v2 build compiles, 12/12 tests pass, and SysForge.exe (9.8 MB) launches. The Jarvis model download and chat have NOT been tested end to end yet.
- **llama-cpp-2 build:** uses `default-features = false, features = ["openmp"]`. The "common" library made MSBuild throw OutOfMemoryException.

## Not done yet
1. Test Jarvis end to end: download (2.5 GB), then load and chat.
2. **`src/tweaks.rs`:**
   - Add the new Maintenance tasks: WU reset, WMI verify, battery/energy/sleep reports, disk health, Defender scan and signature update, winget upgrade, Store reset, spooler reset, hibernation reduced/off, CompactOS query, gpupdate, mdsched, DISM analyze, gentle component cleanup.
   - Add confirm prompts for the destructive tasks.
3. **System Health page** (new): RAM via `win::memory`, uptime, Get-PhysicalDisk, Get-MpComputerStatus, pending-reboot keys, battery report XML, Memory Integrity status. Jarvis's page id is "health".
4. **Build:**
   - Set `CARGO_TARGET_DIR` to a short path (e.g. `C:\sft`) and run unsandboxed. The scratch path is too long for llama.cpp's CMake.
   - Set `LIBCLANG_PATH=C:\Program Files\LLVM\bin` and add VS CMake to PATH: `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin`.
   - Also set `CMAKE_BUILD_PARALLEL_LEVEL=2`, `NUM_JOBS=2` and use `cargo build -j 2`. With full parallelism, MSBuild hits OutOfMemoryException on llama.cpp.
   - The GPU (`vulkan`) feature fails on the ggml `vulkan-shaders-gen` ExternalProject configure (CMake error at `project()`), not because of path length. The default is CPU-only for now. To retry: `cargo build --release --features gpu` with `VULKAN_SDK=C:\VulkanSDK\1.4.363.0`, and look in `out/build/ggml/src/ggml-vulkan/vulkan-shaders-gen-prefix` for the configure log.
5. **Tests:** run `cargo test --release`. There are new tests in `win.rs`, `disk.rs`, `boost.rs` and `jarvis.rs`.
