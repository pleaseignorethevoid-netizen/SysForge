# Tech Context
## Stack
Rust 2021, eframe 0.31, winreg =0.52, ureq, serde, keyring (windows-native), llama-cpp-2 =0.1.161, sha2, trash, rfd.
Feature `gpu` = llama-cpp-2/vulkan (currently broken).
## Build (Windows, MSVC + VS Build Tools C++)
- `CARGO_TARGET_DIR` must be a short path (llama.cpp CMake path-length limit).
- `LIBCLANG_PATH=C:\Program Files\LLVM\bin`; VS CMake on PATH.
- Limit parallelism: `CMAKE_BUILD_PARALLEL_LEVEL=2`, `NUM_JOBS=2`, `cargo build -j 2` (else MSBuild OOM).
- `cargo build --release` → `target\release\sysforge.exe` (~9.8 MB).
- `cargo test --release` (12 tests).
## Constraints
- Windows-only; cannot build/test in the Linux cloud container.
- GPU/Vulkan build fails at ggml `vulkan-shaders-gen` ExternalProject configure; CPU-only default.
