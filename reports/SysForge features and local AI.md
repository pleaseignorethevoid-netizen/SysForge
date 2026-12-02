# Trust Windows' Engines, Embed llama.cpp for Jarvis

SysForge's best additions are the ones that hand the work to Microsoft's own engines and only use raw file deletion or registry writes where Windows has no engine of its own. Most of the reclaimable gigabytes sit in WinSxS, Windows.old/upgrade staging, Delivery Optimization, driver installer leftovers, game shader and depot caches, developer package caches and the user's own large or duplicate files. DISM, Disk Cleanup handlers and the Settings storage page reclaim the system part of that safely. Logs, Prefetch, thumbnails and MRU lists are trivial, and cleaning Prefetch actively slows Windows down. For Game Boost, only three levers have documented effects: the power-mode overlay set to "Best performance", a per-game high-performance GPU preference, and EcoQoS/HighQoS process tagging. Global timer resolution, Nagle, NetworkThrottlingIndex, standby-list purging and service killing are placebo or risky, and the only controlled booster benchmark found measured differences inside the noise. The Tweaks section can safely add about 40 reversible, mostly per-user registry tweaks, as long as the engine snapshots "value absent" as distinct from zero and merges shared semicolon-list values instead of overwriting them. For Jarvis, the best route as of December 2026 is **llama-cpp-2 pinned to `=0.1.161`**, linked statically into the .exe. It runs on the CPU by default, with an optional Vulkan build for the Arc iGPU. Pair it with **Qwen3-4B-Instruct-2507 Q4_K_M** (Apache-2.0, 2.50 GB, non-thinking only) as the default model, Qwen3.5-4B as the upgrade once tested, and Granite-4.2-3B as the small, officially published option. Download the model on first run from a commit-pinned Hugging Face URL, resume with `.part` files and HTTP Range requests, and verify against a hard-coded SHA256. After that one download, Jarvis runs fully offline.

## Most reclaimable gigabytes sit behind Microsoft's own cleanup engines

### Junk Cleaner: add the multi-GB system categories, but route them through DISM, cleanmgr and Settings

The highest-value addition is a "System components" group, and its central rule comes straight from Microsoft: **"Don't delete the WinSxS folder."** Deleting from it "may severely damage your system so that your PC might not boot." SysForge should offer component cleanup in three intensity levels:

- **Gentle:** the scheduled task `schtasks.exe /Run /TN "\Microsoft\Windows\Servicing\StartComponentCleanup"`. It waits **30 days** after a component is superseded and has a **1-hour timeout**.
- **Standard:** `Dism.exe /online /Cleanup-Image /StartComponentCleanup`. It removes superseded versions immediately.
- **Expert, opt-in:** add `/ResetBase`. After this, "all existing update packages can't be uninstalled."

([Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder))

Windows Update Cleanup and Delivery Optimization Files "can reclaim several gigabytes on a machine that has been running for a while" ([TechTarget](https://www.techtarget.com/searchenterprisedesktop/tip/How-to-use-Disk-Cleanup-in-Windows-11)). SysForge can drive these Disk Cleanup handlers headlessly. Run `cleanmgr /sageset:n` once, which stores `StateFlagsNNNN` DWORDs under the `VolumeCaches` key, then run `cleanmgr /sagerun:n` ([Microsoft Support KB253597](https://support.microsoft.com/kb/253597)). Keep n at 9999 or below. Five-digit values such as the popular `65535` get truncated in the value name ([ITmedia](https://atmarkit.itmedia.co.jp/ait/articles/2508/15/news016.html)).

Windows.old should be removed through Microsoft's documented path: Settings > System > Storage > Cleanup recommendations > "Previous Windows installation(s)" ([KB5012334](https://support.microsoft.com/topic/e12f9d84-ad7f-4780-9406-465670157f8e)). The UI must warn that removing it ends rollback ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4357947/windows-old)). The rollback window is 10 days by most Q&A answers and 14 by one, so the exact figure is unsettled.

The Windows Installer cache is the trap category. Users report **30 GB of `.msp` files** in `C:\Windows\Installer` ([Microsoft Tech Community](https://techcommunity.microsoft.com/discussions/windows10space/how-to-safely-delete-30gb-of-msp-files-in-windows-10/4486997)). Microsoft's Setup team, however, says deleting an applied patch breaks future maintenance. Only unregistered patches are candidates, identified by registration-aware logic such as `msizap.exe G!` ([Microsoft DevBlogs](https://devblogs.microsoft.com/setup/how-to-safely-delete-orphaned-patches/)). SysForge should enumerate registered products and patches through the MSI API and **move** orphans to a quarantine folder rather than delete them, the same approach PatchCleaner takes ([gHacks](https://www.ghacks.net/?p=117793)). Sources disagree on `$PatchCache$` ([TheWindowsClub](https://www.thewindowsclub.com/how-to-clean-up-unused-msi-and-msp-files-from-windows-installer-folder) vs [TechNobezz](https://www.technobezz.com/how-to-safely-manage-space-used-by-the-windows-installer-folder)), so leave it off by default. The `MaxPatchCacheSize` policy caps its growth instead ([Microsoft Learn](https://learn.microsoft.com/sv-se/windows/win32/msi/maxpatchcachesize)).

Prefetch belongs on a "never clean" list that explains why. A Microsoft engineer called periodic Prefetch cleaning a bad idea ([Microsoft Learn archive](https://learn.microsoft.com/en-nz/archive/blogs/ryanmy/misinformation-and-the-the-prefetch-flag)). Windows 11 self-limits Prefetch to **1,024 `.pf` files**, and deleting them produced a noticeable app-launch delay in testing ([Windows Latest, Oct 2026](https://www.windowslatest.com/2026/10/26/microsoft-explains-why-deleting-prefetch-can-slow-down-windows-11-as-its-designed-to-speed-up-app-launches/)). WinGet logs at `%LOCALAPPDATA%\Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir` self-prune at 100 files ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/package-manager/winget/troubleshooting)), so they are not worth a category.

Defender history is mostly blocked: BleachBit users hit "Access is denied" from the running service ([Microsoft Tech Community](https://techcommunity.microsoft.com/discussions/windowsinsiderprogram/cannot-clean-windefender-files-/4405607)). Expose only the MPLog and MpCmdRun logs, and never touch Quarantine. Deleting Quarantine removes the ability to restore false positives, even though BleachBit's definition targets it ([BleachBit windows_defender.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/windows_defender.xml)).

A read-only probe on a Windows 11 26H2 (build 26300) machine confirmed that these paths exist:

- `%SystemRoot%\LiveKernelReports`, `%SystemRoot%\SoftwareDistribution\Download`, `%SystemRoot%\Logs\CBS`, `%SystemRoot%\Minidump`
- `%ProgramData%\Microsoft\Windows\WER\ReportQueue` and `ReportArchive`
- `%LOCALAPPDATA%\D3DSCache`, `%LOCALAPPDATA%\CrashDumps`
- `C:\$WINDOWS.~BT` and `C:\Windows\Installer\$PatchCache$`

The same probe found Delivery Optimization's service-profile folder access-denied without elevation. Since the probe ran on 26H2, the support matrix should list 26H2 alongside 24H2 and 25H2.

| New category | Path / command | Admin | Real impact | Recommended handling |
|---|---|---|---|---|
| Component store | `DISM /Online /Cleanup-Image /StartComponentCleanup` (+ opt-in `/ResetBase`) | Yes | GBs | Engine only; never raw delete ([MS Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)) |
| Previous install / staging | `C:\Windows.old`, `C:\$WINDOWS.~BT`, `C:\$WINDOWS.~WS` | Yes | 10s of GB | Settings / cleanmgr handler; warn about rollback ([KB5012334](https://support.microsoft.com/topic/e12f9d84-ad7f-4780-9406-465670157f8e)) |
| WU + Delivery Optimization | cleanmgr "Windows Update Cleanup", "Delivery Optimization Files" via `/sagerun` | Yes | Several GB ([TechTarget](https://www.techtarget.com/searchenterprisedesktop/tip/How-to-use-Disk-Cleanup-in-Windows-11)) | Engine |
| Installer orphans | `%SystemRoot%\Installer\*.msi, *.msp` not registered | Yes | Up to 30 GB reported | MSI-API check, move to quarantine ([DevBlogs](https://devblogs.microsoft.com/setup/how-to-safely-delete-orphaned-patches/)) |
| Teams (new) cache | `%LOCALAPPDATA%\Packages\MSTeams_8wekyb3d8bbwe\LocalCache\Microsoft\MSTeams` | No | 100s of MB | Quit Teams first; warns logs are lost ([MS Learn](https://learn.microsoft.com/en-us/troubleshoot/microsoftteams/teams-administration/clear-teams-cache)) |
| Discord | `%APPDATA%\discord*\{Cache,Code Cache,GPUCache}` | No | 100s of MB | Leave `Cookies`/`Local Storage`; clears favorited GIFs ([BleachBit](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/discord.xml)) |
| VS Code family | `%APPDATA%\{Code,Cursor,Windsurf,VSCodium}\{Cache,CachedData,CachedExtensionVSIXs,Code Cache,GPUCache,logs,Crashpad}` | No | 100s of MB–GB | Skip `User\History` (local file history) ([BleachBit](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/vscode.xml)) |
| Chromium browsers (cache only) | `<User Data>\<Profile>\{Cache,Code Cache,GPUCache,DawnCache,...}` + `GrShaderCache`, `ShaderCache` | No | 100s of MB | History/cookies/`Login Data` opt-in with warnings ([BleachBit](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/chromium.xml)) |
| Event logs | `wevtutil cl <log> /bu:<file>.evtx` | Yes | Small | Off by default; prefer `wevtutil sl <log> /ms:<bytes>` ([MS Learn](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/wevtutil)) |
| Prefetch | `%SystemRoot%\Prefetch` | — | Negative | **Never clean**; show explanation ([Windows Latest](https://www.windowslatest.com/2026/10/26/microsoft-explains-why-deleting-prefetch-can-slow-down-windows-11-as-its-designed-to-speed-up-app-launches/)) |

Electron and Chromium apps all share the same safe-to-delete subfolders (`Cache`, `Code Cache`, `GPUCache`, the Dawn caches, `Crashpad`, `logs`). They also share the same unsafe ones (`Local Storage`, `IndexedDB`, `Cookies`, `Session Storage`). That argues for a **data-driven cleaner definition format** with these fields: roots (env-var plus glob), targets, excludes, `min_age_days`, `requires_admin`, process names that must not be running, warning text and risk level.

Model the format on CleanerML concepts rather than copying BleachBit's XML, which is GPL-3.0 ([BleachBit docs](https://docs.bleachbit.org/cml/cleanerml.html)). Use a tool's own CLI wherever one exists, such as `npm cache clean` and `pip cache purge`. Event logs are capped by `/ms` (minimum 1,048,576 bytes), so clearing them frees little. Clearing also destroys troubleshooting history, so the safe default is "export then clear", with Security excluded ([Microsoft Learn: wevtutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/wevtutil)).

### Disk Usage: MFT scanning, squarified treemaps, staged duplicate hashing and Recycle Bin deletes

The speed gap between disk analyzers comes from **reading the NTFS Master File Table directly** when elevated. WizTree works this way and falls back to normal enumeration without admin ([WindowsForum](https://windowsforum.com/news/wiztree-fast-ntfs-mft-scans-explained-admin-setup-folder-modes-and-windirstat.447023/)). WinDirStat 2.x now also advertises "accelerated local NTFS scans" when elevated, along with these features ([windirstat.net](https://windirstat.net/)):

- treemaps, sunbursts and flame graphs
- a duplicate finder with "sparse hashing"
- logical vs physical size comparison
- snapshots and CSV/JSON export

SysForge's non-elevated fallback should be a parallel directory walk using `FindFirstFileExW` with `FIND_FIRST_EX_LARGE_FETCH`, which uses a larger buffer for directory queries. Add `FIND_FIRST_EX_ON_DISK_ENTRIES_ONLY` so the scan never hydrates OneDrive placeholders, and use `\\?\` paths to exceed MAX_PATH ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findfirstfileexw)).

For visualization, the standard algorithm is the **squarified treemap** of Bruls, Huizing and van Wijk (2000). It greedily adds size-sorted items to a row while the worst aspect ratio improves, which avoids the thin slivers of slice-and-dice layouts ([paper](https://classes.engineering.wustl.edu/cse557/readings/squarified-treemap.pdf)). The `treemap` crate (0.3.2) already implements it ([docs.rs](https://docs.rs/crate/treemap/latest)). All user-initiated deletes should go to the Recycle Bin via `trash::delete_all` from the `trash` crate (v5.4.0), which also has list, restore and purge on Windows ([docs.rs](https://docs.rs/trash/latest/trash/)).

The rest of the Disk Usage design follows from those foundations:

- **Duplicate finder:** dedupe hardlinks by volume serial plus file ID, group by exact size, then partial-hash the first and last 4–64 KB, then run a full BLAKE3 or xxHash3-128 hash. Optionally do a byte-compare before deletion.
- **Developer-junk finder:** list `node_modules`, `target`, `bin/obj`, `.gradle`, `.venv` and `__pycache__` under project folders. These folders routinely dwarf system junk on developer machines.
- **Breakdowns:** file-type breakdown, a top-N largest-files heap, an old-file filter and an empty-folder finder that excludes `%SystemRoot%`, `%ProgramFiles%` and app-package folders.
- **Inaccessible space:** an "inaccessible" bucket equal to volume-used minus scanned, so non-admin scans don't hide `pagefile.sys` and `System Volume Information`.

## Startup and Maintenance gain most from visibility and Microsoft's documented repair commands

### Startup: mirror Task Manager's flags, add the hidden autostart surfaces, and show publisher and impact

Task Manager's enable/disable is not a deletion. It writes a flag under `HKCU|HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\{Run,Run32,StartupFolder}` and leaves the `Run` value in place ([CodeProject](https://forum.codeproject.com/post/3613487)). SysForge should toggle the same flag so its state stays consistent with Task Manager and Settings.

The byte format is undocumented. Community sources say `02` means enabled and `03` disabled. The build-26300 probe, however, also found `01` on an enabled item. So treat the first byte heuristically and test against Task Manager rather than hard-coding two values.

Microsoft's Run-key locations ([Microsoft Support](https://support.microsoft.com/hu-HU/Windows/Experience/startup-boot/configure-startup-applications-in-windows)) are only the start. The non-admin probe showed that all of these can be read without elevation:

- Logon and boot scheduled tasks: 40 on the test box via `Get-ScheduledTask` trigger filtering. Prefer it to `schtasks /query /fo csv`, whose column headers are localized.
- Service start modes, including the separate `DelayedAutoStart` flag.
- Winlogon `Shell` and `Userinit`, with `Shell = explorer.exe` as the normal value.
- `AppInit_DLLs` and `LoadAppInit_DLLs`.
- Edge's `Preferences` files for listing extensions.

Two of these are useful security checks: flag any non-default Winlogon value, and flag a non-empty `AppInit_DLLs` combined with `LoadAppInit_DLLs = 1`.

Shell icon overlays are another useful diagnostic. Windows supports only **15 overlay slots, 4 of them reserved**, taken in alphabetical order from `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\ShellIconOverlayIdentifiers` ([Microsoft KB 3106961](https://support.microsoft.com/en-us/kb/3106961); [Raymond Chen](https://devblogs.microsoft.com/oldnewthing/20190313-00/?p=101094)). That is why OneDrive's space-prefixed entries push Dropbox and TortoiseGit icons out of the visible set ([ghacks](https://www.ghacks.net/2016/07/24/fix-sync-icons-not-showing-explorer/)).

For a "Startup impact" column, reuse Task Manager's documented thresholds ([Microsoft AskPerf](https://techcommunity.microsoft.com/blog/askperf/windows-8--windows-server-2012-the-new-task-manager/375149); [WinHelpOnline](https://www.winhelponline.com/blog/task-manager-startup-impact-calculated-bootckcl/)):

| Impact | CPU at startup | Disk I/O at startup |
|---|---|---|
| High | more than 1 s | or more than 3 MB |
| Medium | 300 ms–1 s | or 300 KB–3 MB |
| Low | less than 300 ms | and less than 300 KB |

Task Manager's underlying numbers come from a boot trace that needs admin. SysForge will have to approximate them, for example by sampling process CPU time just after logon.

The ideal boot-duration source is Event 100 in `Microsoft-Windows-Diagnostics-Performance/Operational`, which records `BootTime`, `MainPathBootTime` and `BootPostBootTime` ([TechNet wiki](https://learn.microsoft.com/en-us/archive/technet-wiki/11559.event-id-100-windows-diagnostics-performance)). It is not always logged ([KB 2966921](https://support.microsoft.com/en-us/kb/2966921)), and the probe showed it is **unreadable without admin**. The no-admin fallbacks are Kernel-General Event 12, Kernel-Boot Event 27 (boot type 0x0 = cold, 0x1 = fast startup) and the `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power\FwPOSTTime` value, which is Task Manager's "Last BIOS time".

A Publisher column must handle catalog signing. `Get-AuthenticodeSignature` reports `SignatureType = Catalog` for OS binaries such as `explorer.exe`, so a tool that checks only embedded signatures will wrongly flag Windows files as unsigned.

### Maintenance: a curated command runner with admin gating and irreversibility warnings

The Maintenance section should wrap documented commands and state plainly which ones need elevation and which ones cannot be undone. The Windows Update reset should follow Microsoft's procedure exactly ([Microsoft Learn](https://learn.microsoft.com/en-us/troubleshoot/windows-client/installing-updates-features-roles/additional-resources-for-windows-update)):

1. Stop `bits`, `wuauserv` and `cryptsvc`.
2. Delete `qmgr*.dat`.
3. Rename (do not delete) `SoftwareDistribution\DataStore`, `SoftwareDistribution\Download` and `System32\catroot2` to `.bak`.
4. Run `netsh winsock reset`.
5. Restart the services.

Skip the `sc.exe sdset` ACL step, which Microsoft marks as not recommended.

WMI repair should run `winmgmt /verifyrepository` first. Use `/salvagerepository` only on a failure such as `ERROR_INTERNAL_DB_CORRUPTION` (1358). Microsoft warns "do not delete the WMI repository as a first action" ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/wmisdk/winmgmt)). The probe confirmed that verification returns `0x80041003 Access denied` without admin.

One platform change matters here: **WMIC has been removed** from supported Windows 11 builds starting with the August 2026 preview update, and is not available as a Feature on Demand ([KB 5067470](https://support.microsoft.com/help/5067470); [PCWorld](https://www.pcworld.com/article/3214856/microsoft-is-killing-this-25-year-old-windows-tool-your-scripts-might-break.html)). Any WMIC-based code path must move to CIM or COM, for example via the `wmi` crate.

| Maintenance action | Command | Admin (probe-tested non-admin) | Note |
|---|---|---|---|
| Battery health report | `powercfg /batteryreport /xml /output <file>` | No | The only no-admin route to design vs full capacity ([MS Learn](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)) |
| Energy / sleep study | `powercfg /energy`, `/sleepstudy` | Yes | `/energy` samples 60 s by default |
| Shrink hiberfil, keep Fast Startup | `powercfg /hibernate /size 0` then `/hibernate /type reduced` | Yes | Reduced type supports Fast Startup only ([MS Learn](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)) |
| Old driver packages | `pnputil /enum-drivers /format csv` then `pnputil /delete-driver oemNN.inf` | Enumerate: No; delete: Yes | Group by Original Name + Provider, keep the newest; **never `/force`** |
| CompactOS status | `compact /compactos:query` | No | Changing the state needs admin |
| App updates | `winget upgrade --all --silent --accept-package-agreements --accept-source-agreements` | No | Plain `winget upgrade` gives a list-only preview |
| Component store | `DISM ... /StartComponentCleanup [/ResetBase]` | Yes | `/ResetBase` is irreversible ([MS Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)) |
| WMI | `winmgmt /verifyrepository` then `/salvagerepository` | Yes | Use `/resetrepository` only as a last resort ([MS Learn](https://learn.microsoft.com/en-us/windows/win32/wmisdk/winmgmt)) |

A no-admin **System Health dashboard** fits naturally under Maintenance. The probe showed these sources all work non-elevated:

- OS build, uptime and pagefile usage (`Win32_PageFileUsage`).
- Disk `HealthStatus` via `Get-PhysicalDisk`.
- Defender state via `Get-MpComputerStatus`, including Passive Mode when a third-party antivirus is primary.
- Activation via `SoftwareLicensingProduct`. This query takes seconds, so run it async.
- Pending-reboot keys (`...\WindowsUpdate\Auto Update\RebootRequired`, `...\Component Based Servicing\RebootPending`, and `PendingFileRenameOperations`, which is noisy and should be weighted lower).

These fail without admin and should show "requires admin":

- SMART-style data from `Get-StorageReliabilityCounter` (wear, temperature, power-on hours).
- ACPI thermal zones.

`Win32_VideoController.AdapterRAM` is a uint32 that caps near 4 GB, so read VRAM through DXGI instead.

The `sysinfo` crate is at **0.40.5 (released 2026-11-30, MSRV 1.95)**, and its 0.40 examples show constructors such as `Components::new_with_refreshed_list()` returning `Result` ([crates.io](https://crates.io/api/v1/crates/sysinfo); [docs.rs](https://docs.rs/sysinfo/latest/sysinfo/)). Code written against 0.3x will need updating.

## Game Boost earns real gains from three levers, and the rest is placebo

The evidence is unambiguous that booster apps are not FPS machines. The only controlled test found, gHacks' benchmark of Razer Cortex, scored **3072 vs 3074** on Fire Strike and **9293 vs 9262** on Sky Diver, which is within noise ([gHacks](https://www.ghacks.net/2015/05/23/do-game-boosters-improve-pc-gaming-performance/)). Razer publishes claims but no measurements ([Razer](https://www.razer.com/cortex/booster)). Even Windows 11's Xbox mode uses less RAM without raising game performance ([Notebookcheck](https://notebookcheck.net/Windows-11-Xbox-mode-reportedly-uses-less-RAM-vs-stock-Windows-11-but-it-doesn-t-result-in-more-gaming-performance.1322584.0.html)). SysForge should market Game Boost as "maximum performance mode with less background interference", and should include a frame-time A/B measurement (PresentMon) so users see real effects rather than promises.

**Lever 1, the power overlay, is the strongest documented setting.** On Balanced or Balanced-derived plans, the "Best performance" slider position opts **every app out of power throttling**, and Microsoft says power throttling is otherwise always engaged ([Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)). The overlay GUIDs as Windows 11 reports them are:

| Slider position | Overlay GUID |
|---|---|
| Best power efficiency | `961cc777-2547-4f9d-8174-7d86181b8a7a` |
| Balanced | `00000000-0000-0000-0000-000000000000` (the null GUID) |
| Best performance | `ded574b5-45a0-4f42-8737-46345c09c238` |

([power-mode-tray](https://github.com/9enki/power-mode-tray); [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider))

SysForge sets the overlay through the undocumented powrprof.dll exports `PowerSetActiveOverlayScheme` and `PowerGetEffectiveOverlayScheme`, loaded with `GetProcAddress`. These calls **need no admin** and change only the current power source (AC or DC). They are refused while Energy Saver is on. The restore procedure:

1. Read the current overlay GUID and persist it to disk, together with the AC/DC state at that moment.
2. Set the Best performance GUID.
3. On restore, write back the saved GUID exactly as read. Do not map it to a mode name.

On desktops already running a High Performance plan, leave the plan alone.

**Lever 2 is the per-game GPU preference** on hybrid-graphics laptops. Write REG_SZ `GpuPreference=2;` to `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, using the full exe path as the value name. It needs no admin, and deleting the value restores the default ([ElevenForum](https://elevenforum.com/t/change-graphics-performance-preference-for-apps-in-windows-11.5675/)). The value is a semicolon list that can also hold `AutoHDREnable` ([Kapil Arya](https://www.kapilarya.com/?p=27881)), so SysForge must parse it and merge tokens rather than overwrite. Games read the preference at launch, so it belongs in a persistent per-game profile, not the live toggle.

**Lever 3 is EcoQoS tagging** via `SetProcessInformation(ProcessPowerThrottling)` ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)):

- **The game gets HighQoS:** ControlMask = EXECUTION_SPEED, StateMask = 0.
- **A configurable background list gets EcoQoS:** both masks set. Examples are OneDrive, SearchIndexer, browsers and launchers. Microsoft says EcoQoS reduces frequency or uses "more power efficient cores", which on hybrid CPUs frees P-cores.
- **Optionally lower background memory priority** with `ProcessMemoryPriority`, which Microsoft recommends for indexers.
- **Restore** by resetting both masks to 0 (system-managed) on each PID touched. Store PID plus creation time to avoid acting on a reused PID.

| Technique | Verdict | Evidence |
|---|---|---|
| Overlay → Best performance | **Ship (default)** | Documented throttling opt-out ([MS Learn](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)) |
| `GpuPreference=2;` per game | **Ship (profile)** | Prevents an iGPU fallback on hybrid laptops |
| HighQoS game / EcoQoS background | **Ship (default)** | Documented scheduler hints ([MS Learn](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)) |
| Optimizations for windowed games | **Recommend, don't toggle** | Flip model gives lower latency and enables Auto HDR/VRR ([Microsoft Support](https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952)) |
| VBS / Memory Integrity | **Inform only** | 0–10% typical ([Tom's Hardware](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090)), ~5% average ([HotHardware](https://hothardware.com/news/default-windows-setting-choke-game-performance-on-flagship-gpus)), up to ~30% on old CPUs ([TechSpot](https://www.techspot.com/news/97963-default-windows-setting-can-restrict-gaming-performance-up.html)); Microsoft warns the device "may be vulnerable" ([Microsoft Support](https://support.microsoft.com/en-us/topic/a255f612-2949-4373-a566-ff6f3f474613)) |
| Game Mode | **Leave on, read only** | Mixed: CS2 1% lows rose 142.3→154.6 with it on ([iGeeksBlog](https://www.igeeksblog.com/turning-off-windows-game-mode-improved-gaming-performance/)); hurt in 2 of 3 CPU-bound titles in another test ([WindowsForum](https://windowsforum.com/windows-news.4/windows-11-game-mode-can-hurt-cpu-bound-fps-in-some-games.441277/)) |
| Global timer resolution | **Don't ship** | Since Windows 10 2004 it "no longer affects global timer resolution"; Windows 11 ignores requests from occluded or minimized processes ([MS Learn](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timebeginperiod)); the registry override is undocumented ([Dawson](https://randomascii.wordpress.com/2020/10/04/windows-timer-resolution-the-great-rule-change/)) |
| Standby-list purge (ISLC-style) | **Manual, admin, low-RAM only** | Anecdotal evidence only ([gHacks](https://www.ghacks.net/2018/10/29/remove-stutter-in-windows-10-games-with-intelligent-standby-list-cleaner/); [tier1settings](https://tier1settings.com/intelligent-standby-list-cleaner-islc-guide/)) |
| Do Not Disturb control | **Read state, deep-link** | `FocusSessionManager.TryStartFocusSession` is a Limited Access Feature that needs a Microsoft token ([MS Learn](https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager)); the legacy `NOC_GLOBAL_SETTING_TOASTS_ENABLED` value no longer works ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/12428433)) |

No measured benchmark was found isolating the effect of stopping Windows Update, Search, SysMain or Delivery Optimization during play. Stopping `wuauserv` mid-install is the riskiest of these, so service killing stays out of the default boost.

Every change should be written to a crash-safe JSON journal *before* it is applied, recording target, original value, new value and process identity. On startup, an unrestored journal triggers a restore. Settings are restored only if their current value still equals what SysForge set, so changes the user made during play are not clobbered.

## Tweaks can add 40 reversible settings if the engine respects "absent" and shared values

Two implementation rules decide whether a tweak manager is truly reversible:

- **Many defaults are "value absent", not 0.** Restore must therefore delete the value, and delete the key if SysForge created it. Winutil models this as `OriginalValue = <RemoveEntry>` ([winutil tweaks.json](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json)).
- **Shared values need token-level merge and un-merge.** This applies to `SettingsPageVisibility` (`hide:` lists), `DirectXUserGlobalSettings` (semicolon lists) and `InitialKeyboardIndicators`.

Policy keys under `SOFTWARE\Policies` grey out the matching Settings UI. Deleting the policy restores the user's prior choice, which Microsoft documents for Windows Update ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings)). SysForge should read `EditionID` and grey out tweaks the CSP marks Enterprise/Education-only.

| Tweak | Key | Value → set (default) | Admin | Source |
|---|---|---|---|---|
| Stop Recall snapshots | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI` | `DisableAIDataAnalysis`=1 (absent) | Yes | [MS Learn CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai). **Deletes existing snapshots** |
| Disable Click to Do | same | `DisableClickToDo`=1 (absent) | Yes | [MS Learn CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| Paint AI off | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` | `DisableCocreator`, `DisableGenerativeFill`, `DisableImageCreator`=1 | Yes | [MS Learn CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| Start recommendations off | `HKCU\...\Explorer\Advanced` | `Start_IrisRecommendations`=0 (1) | No | [MS Learn settings ref](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11) |
| Taskbar left / no Task View / never combine | `HKCU\...\Explorer\Advanced` | `TaskbarAl`=0 (1); `ShowTaskViewButton`=0 (1); `TaskbarGlomLevel`=2 (0) | No | [MS Learn settings ref](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11) |
| Hide Widgets / Start "More pins" / all pins | `...\Explorer\Advanced`; `HKCU\...\CurrentVersion\Start` | `TaskbarDa`=0; `Start_Layout`=1; `ShowAllPinsList`=1 | No | [MS Learn settings ref](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11) |
| Seconds in clock | `...\Explorer\Advanced` | `ShowSecondsInSystemClock`=1 (0) | No | [ElevenForum](https://www.elevenforum.com/t/turn-on-or-off-show-seconds-in-system-tray-clock-in-windows-11.10591/) |
| Search box style | `HKCU\...\CurrentVersion\Search` | `SearchboxTaskbarMode` 0–3 (varies; record the original) | No | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| Feedback prompts never | `HKCU\Software\Microsoft\Siuf\Rules` | `NumberOfSIUFInPeriod`=0, delete `PeriodInNanoSeconds` | No | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| Inking/typing personalization off | `HKCU\Software\Microsoft\InputPersonalization` | `RestrictImplicitInkCollection`=1, `RestrictImplicitTextCollection`=1; `TrainedDataStore\HarvestContacts`=0 | No | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| App-launch tracking off | `...\Explorer\Advanced` | `Start_TrackProgs`=0 (absent) | No | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| Remove Gallery / Home from nav pane | `HKCU\Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}` / `{f874310e-b6b7-47dc-bc84-b9e6b38f5903}` | `System.IsPinnedToNameSpaceTree`=0 | No | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json). Hiding Home requires LaunchTo=This PC |
| Dark mode | `HKCU\...\Themes\Personalize` | `AppsUseLightTheme`=0, `SystemUsesLightTheme`=0 | No | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| "Finish setting up" nag off | `HKCU\...\UserProfileEngagement` | `ScoobeSystemSettingEnabled`=0 | No | [ElevenForum](https://www.elevenforum.com/t/enable-or-disable-lets-finish-setting-up-your-device-in-windows-11.5205/post-102516) |
| Edge Startup Boost / background off | `HKLM\SOFTWARE\Policies\Microsoft\Edge` | `StartupBoostEnabled`=0, `BackgroundModeEnabled`=0 | Yes | [MS Learn](https://learn.microsoft.com/DeployEdge/microsoft-edge-browser-policies/startupboostenabled). Shows a "Managed by your organization" banner |
| No auto-restart while signed in | `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU` | `NoAutoRebootWithLoggedOnUsers`=1 | Yes | [MS Learn](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings) |
| Exclude drivers from WU | `...\WindowsUpdate` | `ExcludeWUDriversInQualityUpdate`=1 | Yes | [MS Learn](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings) |
| Delivery Optimization LAN-only / HTTP-only | `HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization` | `DODownloadMode`=1 or 0 | Yes | [Win11Debloat](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| Verbose status / detailed BSOD | `...\Policies\System` `VerboseStatus`=1; `...\Control\CrashControl` `DisplayParameters`=1 | — | Yes | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| Controller Xbox button doesn't open Game Bar | `HKCU\Software\Microsoft\GameBar` | `UseNexusForGameBarEnabled`=0 (1) | No | [MS Learn settings ref](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11) |
| LSA protection, no UEFI lock | `HKLM\SYSTEM\CurrentControlSet\Control\Lsa` | `RunAsPPL`=**2** (absent) | Yes | [MS Learn](https://learn.microsoft.com/en-us/windows-server/security/credentials-protection-and-management/configuring-additional-lsa-protection). Unsigned LSA plug-ins fail to load |
| Edge PUA blocking | `HKLM\SOFTWARE\Policies\Microsoft\Edge` | `SmartScreenPuaEnabled`=1 | Yes | [MS Learn PUA](https://learn.microsoft.com/en-us/defender-endpoint/detect-block-potentially-unwanted-apps-microsoft-defender-antivirus). Defender PUA via `Set-MpPreference -PUAProtection Enabled` |
| Block WPBT firmware executables | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager` | `DisableWpbtExecution`=1 | Yes | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |

Some of these need tiering or extra warnings:

- **Breaking, opt-in only:**
  - Online speech recognition off (`HKCU\Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy\HasAccepted=0`) breaks cloud voice typing.
  - Background apps off (`BackgroundAccessApplications\GlobalUserDisabled=1`) breaks Phone Link and Store-app notifications.
  - Global toasts off (`PushNotifications\ToastEnabled=0`) also hides security alerts.
  - `DisableNotificationCenter` also removes the 24H2 calendar flyout.
- **Approximate placement in the table:** the inking/typing personalization row stands for a privacy group of DWORDs. The same group also includes `Personalization\Settings\AcceptedPrivacyPolicy=0` and `Input\TIPC\Enabled=0` ([winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json)).
- **Policy writes are semi-reversible:**
  - `AllowRecallEnablement=0` physically removes Recall bits and deletes snapshots.
  - `RunAsPPL=1`, as opposed to 2, writes a UEFI variable that can only be cleared with Microsoft's opt-out EFI tool ([Microsoft Learn](https://learn.microsoft.com/en-us/windows-server/security/credentials-protection-and-management/configuring-additional-lsa-protection)). SysForge should refuse to write 1.

A "Myths" panel builds more trust than silently omitting popular tweaks:

- `TurnOffWindowsCopilot` is **deprecated and doesn't affect the new Copilot app** on 24H2+ ([Microsoft Learn CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai)). Copilot removal is a package uninstall, not a registry tweak.
- `TaskbarMn` (Chat) only applies to builds up to 22621 ([Win11Debloat](https://github.com/Raphire/Win11Debloat/wiki/Features)).
- `NoAutoUpdate=1` simply disables automatic updates ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings)).
- Winutil's `HideRecommendedSection` workaround sets `IsEducationEnvironment=1` to fake an education SKU ([winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json)). That is a hack with unknown side effects.

Other classic tweak-guide entries belong in the same panel but have not been re-sourced: disabling Spectre mitigations, UAC, the paging file or SysMain, and setting `LargeSystemCache`, `SvcHostSplitThresholdInKB`, custom `Win32PrioritySeparation`, Nagle or IPv6 `DisabledComponents=0xFF`. Fetch primary citations for each before publishing those explanations. About half of the Explorer and notification keys in the source notes (`ShowRecent`, `UseCompactMode`, `SnapAssist`, lock-screen toast values) are long-standing but were not verified this cycle. Confirm each on a 24H2/25H2 VM by toggling Settings and diffing the registry before shipping.

## Jarvis runs best as statically linked llama-cpp-2 plus a 2.5 GB Apache-licensed 4B model

### Runtime: llama-cpp-2 in-process, CPU by default, Vulkan optional, NPU experimental

**llama-cpp-2 is the only Rust option that is current and has an Intel GPU path.** It is at **0.1.161, published 2026-11-03**, with releases every 1–3 weeks, dual-licensed MIT/Apache-2.0 ([crates.io](https://crates.io/crates/llama-cpp-2)). It links llama.cpp statically by default, so no `static` feature is needed. `LLAMA_STATIC_CRT=1` opts into a static MSVC CRT ([build.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs)). Its build script also fixes slow inference in Rust debug builds by re-injecting `/O2`.

The alternatives fall short:

- **candle:** 0.11.1, CUDA, Metal and WASM backends only ([README](https://github.com/huggingface/candle/blob/main/README.md)).
- **mistral.rs:** CUDA and Metal only, and the crates.io release (0.8.1) lags GitHub's v0.9.5 by six months ([README](https://github.com/EricLBuehler/mistral.rs/blob/master/README.md)).
- **kalosm:** last crates.io release was February 2025 ([crates.io](https://crates.io/crates/kalosm)).
- **edgenai `llama_cpp`:** dead since 2024 ([crates.io](https://crates.io/crates/llama_cpp)).
- **ort:** still at 2.0.0-rc.15, with no ONNX Runtime GenAI Rust crate on crates.io ([crates.io](https://crates.io/crates/ort)).

On a Core Ultra machine, every option except llama.cpp would run CPU-only.

The crate's README says it **does not follow semver**. Pin `llama-cpp-2 = { version = "=0.1.161" }` and wrap it behind an internal trait so upgrades stay contained ([repo](https://github.com/utilityai/llama-cpp-rs)).

The build machine needs MSVC plus CMake (the VS Build Tools CMake component works). The published 0.1.161 also needs libclang, because its sys crate depends on bindgen ^0.72.1 ([crates.io deps](https://crates.io/api/v1/crates/llama-cpp-sys-2/0.1.161/dependencies)). The unreleased 0.1.162 on `main` ships pre-generated bindings and drops bindgen ([sys Cargo.toml](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/Cargo.toml)), so upgrading removes the libclang requirement.

The API names many guides still use are outdated. In 0.1.161, tokenization and decoding live on `model.vocab()`: `tokenize(bytes, add_special, parse_special) -> Vec<LlamaToken>`, `is_eog(tok)` and `token_to_piece(tok, special, lstrip) -> Vec<u8>`. `str_to_token`, `AddBos` and `is_eog_token` are gone ([docs.rs 0.1.161](https://docs.rs/llama-cpp-2/0.1.161/llama_cpp_2/)). Other details of the current API:

- `with_n_ctx` takes `Option<NonZeroU32>`.
- `LlamaModelParams::with_progress_callback` can drive an egui load bar.
- `json_schema_to_grammar` plus `LlamaSampler::grammar(&model, &gbnf, "root")` give constrained output through the default `common` feature, which adds about 14 MB of link input.
- `model.apply_chat_template` calls llama.cpp's built-in **template pattern matcher, not a full Jinja engine**. The docs suggest minijinja for templates the matcher does not support.

Use the official `simple` example as the skeleton ([examples/simple](https://github.com/utilityai/llama-cpp-rs/blob/main/examples/simple/src/main.rs)). Run inference on a worker thread, stream tokens over a channel and call `request_repaint()`.

Vulkan on the Meteor Lake Arc iGPU works but brings modest gains. llama.cpp's scoreboard lists "Intel Core Ultra 100 Series" at **185.5 tok/s prompt and 8.2 tok/s generation** on Llama-2-7B Q4_0. **Flash attention cuts the prompt rate to 77.7 tok/s**, so keep it off on Meteor Lake ([discussion #10879](https://github.com/ggml-org/llama.cpp/discussions/10879)). Users have reported a Vulkan crash with Gemma3n on a 155H ([issue #17389](https://github.com/ggml-org/llama.cpp/issues/17389)) and instability on Lunar Lake ([issue #18946](https://github.com/ggml-org/llama.cpp/issues/18946)).

Measured Ollama numbers on a 185H put CPU generation at **~11 tok/s for 4–5 GB models and ~25 tok/s for a 1.6 GB model**. The iGPU (via IPEX-LLM) managed only 12.6–14.8 tok/s on the larger models and was *slower* than the CPU on the small one ([liutyi wiki](https://wiki.liutyi.info/x/ZwA7Cw)). Decode speed is bound by memory bandwidth, so a 2.2–2.7 GB 4B model should decode at roughly 15–22 tok/s on the CPU alone. That is fast enough for chat. Vulkan's real payoff is faster prompt ingestion and lower CPU load.

Ship the CPU build as the default and Vulkan as an opt-in. Building with the `vulkan` feature requires `VULKAN_SDK` on the build machine for shader compilation. End users need only the GPU driver. Detect a usable device at runtime with `list_llama_ggml_backend_devices()` and fall back to the CPU if none is found.

The NPU is not worth targeting yet. llama.cpp's OpenVINO backend runs Q4_K_M GGUF files on the NPU, but it is "validated specifically on" Lunar Lake and Panther Lake, needs small contexts (the docs use `-c 512`) and supports a subset of ops ([OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)). The `openvino-genai` crate (0.11.2) needs IR models with symmetric INT4 weights and has a default `MAX_PROMPT_LEN` of 1024 ([crates.io](https://crates.io/crates/openvino-genai); [OpenVINO docs](https://docs.openvino.ai/2026/openvino-workflow-generative/inference-with-genai/inference-with-genai-on-npu.html)).

The sensible escape hatch is a bundled **`llama-server.exe` sidecar**. The win-vulkan zip is **36.3 MB**, the win-openvino zip 100.9 MB, and builds ship several times a day ([llama.cpp releases](https://github.com/ggml-org/llama.cpp/releases)). It needs no native build steps, offers OpenAI-compatible streaming and isolates native crashes from the UI. The cost is managing a child process (use a Job Object with kill-on-close), binding only to 127.0.0.1 and parsing SSE. Keep it as the fallback if the C++ build becomes a burden, not as the primary path, since the requirement is to run inside the .exe.

### Model: Qwen3-4B-Instruct-2507 as the default, Qwen3.5-4B after testing, Granite-4.2-3B as the small tier

Qwen3.5-4B has the best vendor scores in its class: IFEval 89.8 and MMLU-Pro 79.1, measured in thinking mode. It is Apache-2.0, but it **runs in thinking mode by default** and uses a new `qwen35` GGUF architecture ([model card](https://huggingface.co/Qwen/Qwen3.5-4B); [GGUF API](https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF?expand[]=gguf)). Inside llama-cpp-2, the prompt is rendered by a template matcher rather than full Jinja. That raises two risks for a first release: `<think>` blocks leaking into answers, and weaker kernel support for the new architecture.

**Qwen3-4B-Instruct-2507** removes that whole class of bugs. It "supports only non-thinking mode", uses the mature `qwen3` architecture, scores IFEval 83.4 and is Apache-2.0 ([model card](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507)). It is the right default. Promote Qwen3.5-4B once an internal evaluation confirms clean non-thinking output on the pinned llama.cpp version.

**Granite-4.2-3B** comes as an official IBM GGUF, the best provenance of the three. It is Apache-2.0 and the smallest at 2.24 GB, but thinking is on by default and must be disabled ([model card](https://huggingface.co/ibm-granite/granite-4.2-3b)).

Why the other candidates lose:

- **Gemma 4 E4B:** now Apache-2.0 ([card](https://huggingface.co/google/gemma-4-E4B-it)), but its Q4_K_M is 4.98 GB, about twice the size and half the speed for text.
- **Llama 3.2 3B:** gated and under its own license ([API](https://huggingface.co/api/models/meta-llama/Llama-3.2-3B-Instruct)).
- **LFM3-1.7B:** carries a custom license ([card](https://huggingface.co/LiquidAI/LFM3-1.7B)).

| Tier | Repo @ commit | File | Bytes | SHA256 |
|---|---|---|---|---|
| **Default** | `unsloth/Qwen3-4B-Instruct-2507-GGUF` @ `a06e946bb6b655725eafa393f4a9745d460374c9` | `Qwen3-4B-Instruct-2507-Q4_K_M.gguf` | 2,497,281,120 | `3605803b982cb64aead44f6c1b2ae36e3acdb41d8e46c8a94c6533bc4c67e597` |
| Upgrade | `unsloth/Qwen3.5-4B-GGUF` @ `e87f176479d0855a907a41277aca2f8ee7a09523` | `Qwen3.5-4B-Q4_K_M.gguf` | 2,740,937,888 | `00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4` |
| Small / official | `ibm-granite/granite-4.2-3b-GGUF` @ `c40945d71cd90f249a56985e8155551a9188dc30` | `granite-4.2-3b-Q4_K_M.gguf` | 2,244,011,552 | `e0406663965846ae22a403456eb826ccce5f450840491f71952f18a7cb78e7d5` |
| Low-RAM | `unsloth/Qwen3.5-2B-GGUF` | `Qwen3.5-2B-Q4_K_M.gguf` | 1,280,835,840 | `aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223` |
| Quality (32 GB RAM) | `ibm-granite/granite-4.2-8b-GGUF` @ `40810e10af3567962da08f06a982d795f4238bd5` | `granite-4.2-8b-Q4_K_M.gguf` | 5,347,917,952 | `16a9369d0805f80b7377d25d87f937a90c05dc04ad79173a52001e42c9aab311` |

Sources: the Hugging Face tree APIs for [Qwen3-4B-2507](https://huggingface.co/api/models/unsloth/Qwen3-4B-Instruct-2507-GGUF/tree/main), [Qwen3.5-4B](https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF/tree/main), [Granite 3B](https://huggingface.co/api/models/ibm-granite/granite-4.2-3b-GGUF/tree/main), [Qwen3.5-2B](https://huggingface.co/api/models/unsloth/Qwen3.5-2B-GGUF/tree/main) and [Granite 8B](https://huggingface.co/api/models/ibm-granite/granite-4.2-8b-GGUF/tree/main). Every one of these GGUFs embeds its chat template. The models' native contexts run from 128K to 262K tokens, so **always set `n_ctx` explicitly to 4096–8192**, or llama.cpp will try to allocate a huge KV cache. At those context sizes, plan for roughly 3.5–4.5 GB of RAM for the 4B models.

### Download and verification: resolve the redirect yourself, resume with Range, verify SHA256, rename atomically

Use the commit-pinned URL `https://huggingface.co/{repo}/resolve/{commit}/{file}`. A HEAD request on it returns **302** to a signed `cdn.hf.co` URL that expires after about an hour. The response also carries:

- `X-Linked-Size`
- **`X-Linked-ETag`, which equals the file's SHA256**
- `X-Repo-Commit`
- a rate-limit policy of 3,000 resolves per 300 s for unauthenticated clients

The CDN serves `206 Partial Content` for `Range` requests, and no token or Xet client is needed for public repos ([resolve URL](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf), observed 2026-12-02).

With ureq 2.x, build the agent with these settings ([ureq AgentBuilder](https://docs.rs/ureq/2.12.1/ureq/struct.AgentBuilder.html)):

- `.redirects(0)`, so SysForge can read the hub headers and re-resolve the expiring CDN URL on every retry.
- `timeout_connect(30s)` and a per-read `timeout_read(60s)`.
- **Never the overall `.timeout()`.** It covers body reading, which would kill multi-GB downloads.

Each download attempt then works like this:

1. Cross-check `X-Linked-Size` and `X-Linked-ETag` against the hard-coded manifest.
2. Send `Range: bytes={part_len}-`.
3. Accept only a 206 whose `Content-Range` begins at that offset. A 200 means the server ignored the range, so truncate and restart. A 416 means the file is already complete, so go straight to verification.
4. Stream through `.take(remaining)` into `%LOCALAPPDATA%\SysForge\models\<file>.part`, updating progress every 200 ms.
5. Hash the finished file with `sha2`. On a mismatch, delete the `.part`.
6. On a match, `sync_all`, then `rename` to the final name in the same directory.

Ship the Apache/MIT license texts in the third-party notices. Because the app fetches the weights from Hugging Face at runtime rather than bundling them, SysForge does not redistribute them itself.

Grounding matters more than model size at 4B. Jarvis should work like this:

- **System prompt (150–250 tokens):** forbids invented commands, paths and IDs.
- **Context per turn:** inject a compact `SYSTEM STATE` block plus an `AVAILABLE TWEAKS` whitelist of 10–20 IDs.
- **Few-shot examples:** one or two, including an "I don't have data on that" case.
- **Sampling:** temperature around 0.3–0.5, below Qwen's general-purpose recommendation of 0.7 with top_p 0.8 and top_k 20 ([Qwen card](https://huggingface.co/Qwen/Qwen3.5-4B)).
- **Action output:** either `[[tweak:id]]` tags filtered against the whitelist in Rust, or, better, a `json_schema_to_grammar` constraint whose `actions` array is an enum of allowed IDs, so invalid IDs cannot be produced at all.

Every suggested action still requires a user click to apply. Jarvis advises; the same reversible tweak engine executes.

## Conclusion

Across all six sections, safety and value point to the same design: SysForge should be an **orchestrator of Windows' own mechanisms plus a journal**, not a collection of hacks. In the system areas with the most to gain (WinSxS, upgrade staging, WU and Delivery Optimization caches, Installer orphans, power policy, scheduler QoS), Microsoft already provides an engine or a documented API. The popular hacks in those same areas (deleting Prefetch, global timer resolution, killing services, disabling security) turn out to be placebo or harmful on 24H2–26H2. A single change journal that records "absent vs value", merges shared values and refuses irreversible writes such as `RunAsPPL=1` makes Tweaks, Game Boost and Jarvis's suggestions safe to undo. That journal is the infrastructure worth building first.

For Jarvis, the Meteor Lake hardware fact reshapes the brief. Decode speed is bound by memory bandwidth that the CPU and iGPU share, so a statically linked CPU build of llama.cpp with a 2.5 GB non-thinking 4B model already delivers usable chat speed. The GPU and NPU only fine-tune that. Model quality is now less of a constraint than template and thinking-mode handling, so the safest default is the model that never thinks. The real risks to manage are llama-cpp-2's lack of semver and the move to the `qwen35` architecture. Pin the crate version and the model commit, keep a small evaluation set of about 50 Windows-troubleshooting prompts, and gate every upgrade on that set.
