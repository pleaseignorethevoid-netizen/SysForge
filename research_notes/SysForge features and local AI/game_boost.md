# Game Boost mode on Windows 11 (24H2/25H2): evidence-backed techniques vs placebo, and how to implement them reversibly in Rust

Research scope note: 20 tool calls (searches and fetches). Primary sources were Microsoft Learn and Microsoft Support. Benchmarks came from Tom's Hardware, PCWorld, HotHardware, TechSpot, gHacks and iGeeksBlog. Bruce Dawson's blog and open-source GitHub projects were also used. Items marked "UNVERIFIED (training knowledge)" were not confirmed by a source in this session. The report writer should treat them as implementation hints, not cited facts.

---

## 1. Power: the power-mode slider (overlay schemes) on Modern Standby laptops, plus High/Ultimate Performance plans on desktops

### Takeaway
On Balanced-plan machines, including Modern Standby laptops such as a Core Ultra 9 185H, the single most effective and easily reversible lever is the power-mode slider. The app sets it with the undocumented powrprof.dll functions `PowerSetActiveOverlayScheme` and `PowerGetEffectiveOverlayScheme`. They need no admin rights and change only the current power source (AC or DC). "Best performance" also opts every app out of power throttling. Three of the four GUIDs in the brief are confirmed. `3af9b8d9-...` is a Windows 10-era "Better Performance" ID that Windows 11 does not appear to report: there, Balanced is the null GUID.

### Cited Findings
- **The slider exists only on Balanced or Balanced-derived plans.** "The slider will appear on a device only when the Balanced power plan, or any plan that is derived from Balanced, is selected." After switching to Balanced, users cannot go back to High Performance from the UI, only from the command line via powercfg. — [Microsoft Learn: Customize the Windows performance power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **Official overlay GUIDs (provisioning settings DefaultOverlayAcPowerScheme / DefaultOverlayDcPowerScheme):**
  - `961cc777-2547-4f9d-8174-7d86181b8a7a` = Better Battery (Windows 11 calls it "Best power efficiency")
  - `3af9B8d9-7c97-431d-ad78-34a8bfea439f` = Better Performance
  - `ded574b5-45a0-4f42-8737-46345c09c238` = Best Performance
  - The AC and DC defaults are configured separately. — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **The INF table gives a different ID for Better Performance.** It lists Better Battery `{961CC777-...}` (alias BetterBatteryLifeOverlay), Better Performance `{381B4222-F694-41F0-9685-FF5BB260DF2E}` (the Balanced scheme GUID, alias "Balanced"), and Best Performance `{DED574B5-...}` (alias MaxPerformanceOverlay). So the "middle" slider position is effectively "no overlay / plain Balanced." — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **Best Performance opts every app out of power throttling.** "Power throttling is always engaged, unless the slider is set to **Best Performance**. In this case, all applications will be opted out of power throttling." — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **Each slider mode is a "lite" power plan.** It holds only performance-related settings, namely CPU/PPM settings such as EPP and power throttling. Disk and display timeouts are not part of it. OEMs can bind extra settings, such as GPU or thermal settings, to overlays through an INF. — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **Game Mode is independent of the slider** and can be engaged in any slider mode. — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **Microsoft documents a way to listen for slider changes:** the Effective Power Mode API (`PowerRegisterForEffectivePowerModeNotifications`). — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **The GUID-to-mode mapping in Windows 11 projects:**
  - Best power efficiency = `961cc777-2547-4f9d-8174-7d86181b8a7a`
  - Balanced = `00000000-0000-0000-0000-000000000000`
  - Best performance = `ded574b5-45a0-4f42-8737-46345c09c238`
  - — [9enki/power-mode-tray (Rust, windows-sys)](https://github.com/9enki/power-mode-tray); the same mapping appears in [Microsoft Q&A script thread](https://learn.microsoft.com/en-us/answers/questions/1194268/edit-a-posh-script-to-adjust-the-power-mode-slider)
- **No admin rights needed.** power-mode-tray's manifest is `asInvoker` and the project states it needs no administrator rights. — [9enki/power-mode-tray](https://github.com/9enki/power-mode-tray). Several other projects (power-perf, power-mode-toggle, PowerMode) also say the functions are exported from powrprof.dll, are undocumented, and do not require admin. — [search summary over lolochristen/power-perf, hafthalion/power-mode-toggle, AaronKelley/PowerMode](https://github.com/AaronKelley/PowerMode/blob/main/SetPowerMode.cs)
- **The change applies to the current power source only.** power-mode-tray changes "only the current power source (plugged in or on battery)", matching the Settings app, and leaves the other source alone. — [9enki/power-mode-tray](https://github.com/9enki/power-mode-tray)
- **The mode cannot be changed while Energy Saver is on.** The app reads state from a power setting notification and `GetSystemPowerStatus`. — [9enki/power-mode-tray](https://github.com/9enki/power-mode-tray)
- **The modes apply only under the Balanced plan.** One tray utility greys out when High Performance or Power Saver is active and switches to Balanced first. — [search summary of power-mode tray projects](https://github.com/hafthalion/power-mode-toggle)
- **P/Invoke signatures (community, corrected).** Each function returns a `DWORD`, where 0 means success:
  - `uint PowerSetActiveOverlayScheme(ref Guid)`
  - `uint PowerGetActualOverlayScheme(out Guid)`
  - `uint PowerGetEffectiveOverlayScheme(out Guid)`
  - — [Microsoft Q&A thread (community code; accepted answer deleted)](https://learn.microsoft.com/en-us/answers/questions/1194268/edit-a-posh-script-to-adjust-the-power-mode-slider)

### Inferences
- **Rust signatures** (link dynamically via `LoadLibraryW("powrprof.dll")` + `GetProcAddress`, since the functions are not in SDK headers or windows-sys metadata):
  - `extern "system" fn PowerSetActiveOverlayScheme(guid: *const GUID) -> u32`
  - `extern "system" fn PowerGetEffectiveOverlayScheme(out: *mut GUID) -> u32`
  - `extern "system" fn PowerGetActualOverlayScheme(out: *mut GUID) -> u32`
- **Reversible pattern:**
  1. On boost, read `PowerGetEffectiveOverlayScheme` (the user's chosen overlay for the current source) and persist it to disk.
  2. Set `ded574b5-...`.
  3. On restore, set the saved GUID.
  4. Because overlays are stored per power source, also record the AC/DC state at apply time (`GetSystemPowerStatus.ACLineStatus`). If the source changed during play, restore the saved GUID only when back on that source, or restore both if the app saved both.
- **"Effective" vs "actual" (likely, not verified).** "Effective" probably reflects the user's slider choice, while "actual" may reflect system overrides such as Energy Saver or battery saver. Microsoft's slider doc says the user's choice can be overridden by other system signals.
- **Treat `3af9b8d9-...` as a valid input but not an expected output.** Windows 11 tools report Balanced as the null GUID. When restoring, write back whatever GUID was read rather than mapping names.
- **Desktops (High Performance / Ultimate Performance plans), UNVERIFIED (training knowledge):**
  - Plan GUIDs:
    - High Performance `8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`
    - Balanced `381b4222-f694-41f0-9685-ff5bb260df2e`
    - Power Saver `a1841308-3541-4fab-bc81-f71556f20b4a`
    - Ultimate Performance template `e9a42b02-d5df-448d-aa00-03f14749eb61`, which must be duplicated first with `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61` and then activated by its new GUID
  - Switching plans uses `PowerGetActiveScheme` / `PowerSetActiveScheme` (documented, powrprof) or `powercfg /setactive <GUID>`. Save the original active scheme GUID first and restore it afterwards.
  - On Modern Standby (S0ix) systems, the High and Ultimate plans are typically hidden or unavailable. On those systems the slider is the only supported path.
- **Recommended app behavior:**
  - Balanced active: use the overlay.
  - A non-Balanced plan already active (the desktop user chose High Performance): leave it alone.
  - Optionally offer High Performance on desktops that have it, but never delete or modify plans. Only switch the active plan and restore it.

### Gaps
- No Microsoft reference page for `PowerSetActiveOverlayScheme` and its siblings was found; they are undocumented and could change.
- No measured FPS benefit was found for Best performance vs Balanced on a Core Ultra (Meteor Lake) laptop. Gains are likely in sustained clocks and EPP, but no benchmark was found.
- Exact semantics of Effective vs Actual overlay are not confirmed.
- No source confirmed whether calling `PowerSetActiveOverlayScheme` while on DC also changes the AC overlay. The only source found says it changes only the current power source.

---

## 2. Timer resolution (timeBeginPeriod / NtSetTimerResolution) on Windows 11

### Takeaway
Since Windows 10 2004, a timer-resolution request from a booster app no longer gives other processes, such as the game, a guaranteed higher resolution. Windows 11 also ignores requests from occluded or minimized windows. A "set 0.5 ms timer" feature in a third-party app is therefore largely ineffective, plus a power cost, unless it relies on an undocumented global registry switch. Games that need fine timers call `timeBeginPeriod` themselves. Recommendation: skip it, or keep it only as an informational read-out.

### Cited Findings
- **Before vs after 2004.** "Prior to Windows 10, version 2004, this function affects a global Windows setting... Starting with Windows 10, version 2004, this function no longer affects global timer resolution... For processes which have not called this function, Windows does not guarantee a higher resolution than the default system resolution." — [Microsoft Learn: timeBeginPeriod](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timebeginperiod)
- **Windows 11 occlusion rule.** "Starting with Windows 11, if a window-owning process becomes fully occluded, minimized, or otherwise invisible or inaudible to the end user, Windows does not guarantee a higher resolution than the default system resolution." — [Microsoft Learn: timeBeginPeriod](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timebeginperiod)
- **Cost of higher resolution.** It "can also reduce overall system performance, because the thread scheduler switches tasks more often" and "can also prevent the CPU power management system from entering power-saving modes." — [Microsoft Learn: timeBeginPeriod](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timebeginperiod)
- **`PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION`** makes the system ignore a process's timer requests. By default in Windows 11, occluded or minimized non-audible processes may have their requests ignored. — [Microsoft Learn: SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)
- **Dawson: what changed after 2004.** Processes that never called `timeBeginPeriod` see irregular `Sleep(1)` behavior. For example, at an 8 ms global interval, Sleep(1) averaged about 14.5 ms. A process that calls `timeBeginPeriod` still gets what it asked for. — [Bruce Dawson, "Windows Timer Resolution: The Great Rule Change"](https://randomascii.wordpress.com/2020/10/04/windows-timer-resolution-the-great-rule-change/)
- **Undocumented registry switch.** Blog commenters report that `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Kernel` with DWORD `GlobalTimerResolutionRequests=1` restores the old global behavior, and one says it works on Windows 11. Dawson does not recommend it outside testing. Kernel-driver approaches (`ExSetTimerResolution`) were described as insecure and potentially conflicting with anti-cheat. — [Dawson blog and comments](https://randomascii.wordpress.com/2020/10/04/windows-timer-resolution-the-great-rule-change/)
- **Process Lasso** notes its timer-resolution rule has no effect on processes that do not request one themselves, unless "Apply globally" is checked. — [Bitsum Process Lasso docs](https://bitsum.com/apps/process-lasso/docs/rules/timer-resolution/)

### Inferences
- **Recommendation for SysForge.** Do not ship a "timer resolution" boost by default. If included at all, make it "advanced/experimental". It would be an HKLM write needing admin and a reboot, which is not suitable for a toggle-on/toggle-off mode.
- **Useful, low-risk timer action.** Set `PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION` on known background hogs such as browsers, so they stop forcing high-resolution timers. Reverse it with ControlMask=0 (system-managed). Benefit is mostly to power and thermals, so expect only marginal FPS effect.

### Gaps
- No controlled frame-pacing benchmark on Windows 11 comparing a global 0.5 ms timer against default was found.
- No authoritative source confirms the `GlobalTimerResolutionRequests` behavior on 24H2/25H2.

---

## 3. Process priority, CPU affinity, hybrid P/E cores (Thread Director), EcoQoS / power throttling

### Takeaway
The documented, reversible, high-value levers are:
- Explicitly opting the game out of EcoQoS (HighQoS), so the scheduler will not push it onto E-cores or lower its frequency.
- Opting known background processes into EcoQoS, which on hybrid CPUs steers them to E-cores.

`HIGH_PRIORITY_CLASS` is optional and low gain. Hard CPU affinity on hybrid CPUs is risky and should be avoided by default.

### Cited Findings
- **`SetProcessInformation(hProcess, ProcessPowerThrottling, &PROCESS_POWER_THROTTLING_STATE, sizeof)`** requires the `PROCESS_SET_INFORMATION` access right. — [Microsoft Learn: SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)
- **The three documented states** (Version = `PROCESS_POWER_THROTTLING_CURRENT_VERSION`):
  - **EcoQoS (on):** ControlMask = EXECUTION_SPEED, StateMask = EXECUTION_SPEED.
  - **HighQoS (off):** ControlMask = EXECUTION_SPEED, StateMask = 0.
  - **System-managed default:** ControlMask = 0, StateMask = 0.
  - — [Microsoft Learn: SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)
- **What EcoQoS does.** "The system will try to increase power efficiency through strategies such as reducing CPU frequency or using more power efficient cores... EcoQoS should not be used for performance critical or foreground user experiences." If an app does not opt in, "the system will use its own heuristics to automatically infer a Quality of Service level." — [Microsoft Learn: SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)
- **`ProcessMemoryPriority`** (`MEMORY_PRIORITY_INFORMATION`) lowers the default page priority of background processes, so their pages are trimmed first. Microsoft recommends it for background work such as indexers. — [Microsoft Learn: SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)
- **Best performance slider opt-out.** With the slider at Best Performance, all applications are opted out of power throttling. — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **Razer Cortex's marketed features** include a mode that "prioritizes the gaming CPU core" and one that disables CPU sleep. These are vendor claims, not measured. — [Razer Cortex booster page](https://www.razer.com/cortex/booster)

### Inferences
- **Reversible implementation of EcoQoS/HighQoS.** No global API exists to read a process's prior power-throttling state; it is usually system-managed. "Restore" therefore means setting ControlMask=0/StateMask=0 on each PID the app touched, keeping a PID list plus process start time to avoid PID reuse.
- **Priority, UNVERIFIED (training knowledge):**
  - `SetPriorityClass(h, HIGH_PRIORITY_CLASS)` needs `PROCESS_SET_INFORMATION`. Save `GetPriorityClass` first and restore it afterwards.
  - `REALTIME_PRIORITY_CLASS` should never be used: it can starve input and audio threads, and needs `SeIncreaseBasePriorityPrivilege`.
  - Lowering background apps to `BELOW_NORMAL_PRIORITY_CLASS` is a safer alternative.
  - Games protected by anti-cheat (EAC, BattlEye, Vanguard) may deny handle access, so the app must handle `ERROR_ACCESS_DENIED` gracefully.
- **Affinity, UNVERIFIED (training knowledge):** Pinning a game to P-cores via `SetProcessAffinityMask` or CPU Sets (`SetProcessDefaultCpuSets`) is reversible by saving the original mask. On Windows 11 with Thread Director, the scheduler already prefers P-cores for foreground or HighQoS threads, and forced affinity can harm games that spawn more threads than there are P-cores. Offer affinity only as an opt-in per-game override.
- **Meteor Lake caveat (Core Ultra 9 185H, UNVERIFIED):** the chip has 6P + 8E + 2 LP-E cores. Pushing background apps to EcoQoS frees P-cores, which is probably the most meaningful scheduler action available.

### Gaps
- No controlled benchmark was found measuring `HIGH_PRIORITY_CLASS` vs Normal for games on Windows 11.
- No benchmark was found for EcoQoS-ing background apps during gaming.
- No Microsoft doc was fetched on Thread Director/QoS levels; the [Quality of Service](https://learn.microsoft.com/en-us/windows/win32/procthread/quality-of-service) page was referenced but not read.

---

## 4. Pausing background work during play (Windows Update, Search indexer, SysMain, Delivery Optimization, OneDrive, maintenance)

### Takeaway
This session found no measured evidence that stopping these services improves FPS on a modern PC. The only controlled booster test, which mostly closes background apps, showed no difference. Risk varies. Stopping `wuauserv` mid-install is the riskiest. Pausing via Windows Update's own pause mechanism, or temporarily stopping WSearch and SysMain with saved start states, is low-risk but low-value. The value is mainly preventing an occasional disk/CPU spike, such as an update download or an indexer burst, rather than raising average FPS.

### Cited Findings
- **gHacks booster test (2015, GTX 560 Ti, Windows 10 build 10122).** Razer Cortex scored 3072 vs 3074 default on Fire Strike and 9293 vs 9262 on Sky Diver, which is within noise. The author noted that closing background programs manually achieves the same thing. — [gHacks, "Do Game Boosters improve PC gaming performance?"](https://www.ghacks.net/2015/05/23/do-game-boosters-improve-pc-gaming-performance/)
- **Indexers and memory priority.** Microsoft recommends background work such as indexers use low memory priority (`ProcessMemoryPriority`), a gentler alternative to stopping the service. — [Microsoft Learn: SetProcessInformation](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessinformation)

### Inferences (UNVERIFIED implementation details from training knowledge; verify before shipping)
- **Windows Update**
  - **Preferred approach:** do nothing during a session. Windows 11 already avoids restarts during active hours and full-screen use.
  - **If pausing anyway:** use the documented user pause. It writes `PauseUpdatesExpiryTime` and related values under `HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings`, which is admin-only and semi-documented. Restore by deleting the values the app wrote.
  - **Do not** `sc stop wuauserv` / `net stop wuauserv`. It can interrupt an in-progress install, and Windows restarts the service on demand anyway (it is trigger-started), so the gain is fleeting.
  - **Do not** change start types for Windows Update, its Medic Service (WaaSMedicSvc), or UsoSvc. They are protected and self-healing, and it weakens patching.
- **Windows Search (`WSearch`):** `sc stop WSearch` (admin), then restart with `sc start WSearch`. Do not change its start type. A safer alternative is to do nothing: the indexer already backs off when the user is active.
- **SysMain (Superfetch):** stopping it is low value on SSD systems and can increase load times after restart. Not recommended.
- **Delivery Optimization (`DoSvc`):** bandwidth limits live under Settings and Policy. Stopping the service is reversible, but it is trigger-started.
- **OneDrive:** there is no documented public API to pause sync. Options found in practice are `OneDrive.exe /shutdown` and relaunching afterwards (UNVERIFIED), or simply EcoQoS-ing the OneDrive process (documented API, reversible).
- **Scheduled maintenance:** Automatic Maintenance already runs only when idle. The `MaintenanceDisabled` registry value is a system-wide persistent change and should not be part of a toggle mode.
- **General restore pattern:** before stopping any service, record its state (`QueryServiceStatusEx`) and start type (`QueryServiceConfigW`). Restart only services the app itself stopped, never ones that were already stopped. Persist the record to disk so a crash or reboot can be recovered on next launch.
- **Best value/risk ratio:** EcoQoS + below-normal priority + low memory priority applied to a configurable list of background processes (OneDrive, SearchIndexer, browsers, launchers). All are documented APIs and reversed by resetting to system-managed.

### Gaps
- No measured benchmark from Tom's Hardware, Gamers Nexus or Digital Foundry was found isolating Windows Update, the Search indexer, SysMain or Delivery Optimization effects on frame times.
- Exact Windows Update pause registry value names were not verified this session.

---

## 5. Standby memory list purge (ISLC / NtSetSystemInformation MemoryPurgeStandbyList)

### Takeaway
Evidence is anecdotal only. ISLC was created around a 2018–2019 Windows 10 stutter issue, and no controlled, placebo-checked benchmark was found. With ample RAM (32 GB+), there is typically nothing useful to purge. Purging also throws away the file cache, which can increase later load stutter. Classify it as "situational / mostly placebo on modern builds". If implemented, make it a manual, admin-only button, not an automatic boost.

### Cited Findings
- **What ISLC does.** It monitors the standby list and purges it when it exceeds a set size while free memory is below a threshold. It was designed to address game stutter on Windows 10/11. — [gHacks ISLC article](https://www.ghacks.net/2018/10/29/remove-stutter-in-windows-10-games-with-intelligent-standby-list-cleaner/)
- **Evidence is user anecdote.** Forum users on Windows 10 1809/1903 reported that purging helped some stutter, but these are single-user reports. — [Guru3D forum](https://forums.guru3d.com/posts/5670821/); [Wagnardsoft forum](https://www.wagnardsoft.com/forums/viewtopic.php?p=3772)
- **Skeptical views.** Clearing the cache "is not a speed boost by itself," Windows refills the standby list immediately, and with 32 GB+ most games never hit the threshold. — [tier1settings ISLC guide](https://tier1settings.com/intelligent-standby-list-cleaner-islc-guide/)
- **Open question in the community.** A Bitsum (Process Lasso) forum thread asks whether purging helps at all. — [Bitsum community thread](https://community.bitsum.com/forum/index.php?msg=30475)

### Inferences
- **Implementation, UNVERIFIED (training knowledge):**
  - Call `NtSetSystemInformation(SystemMemoryListInformation = 80, &cmd, sizeof(u32))` with `cmd = MemoryPurgeStandbyList (4)`; `MemoryPurgeLowPriorityStandbyList = 5` is the gentler option.
  - The calling token needs `SeProfileSingleProcessPrivilege` enabled via `AdjustTokenPrivileges`, which requires admin.
  - The action is not "reversible" in a state sense, though it is harmless: the cache simply refills.
- **Recommendation:** at most, a manual "purge low-priority standby list" button shown only when available memory is under about 10%. It should not be part of the default Game Boost.

### Gaps
- No controlled frame-time benchmark of standby-list purging on Windows 11 24H2/25H2 was found.
- Microsoft has never documented the underlying bug that ISLC addressed.

---

## 6. Per-app GPU preference, Optimizations for windowed games, Auto HDR, VRR (DirectX UserGpuPreferences)

### Takeaway
Setting the high-performance GPU per game is high-value on hybrid-graphics laptops such as a Core Ultra with a dGPU, because it prevents a game from running on the iGPU. It is per-user (HKCU, no admin) and trivially reversible: delete or restore the value. "Optimizations for windowed games" (flip-model upgrade for DX10/11 windowed and borderless games) is a genuine latency/VRR/Auto HDR enabler documented by Microsoft. However, it is a global user setting with an existing Settings UI, so the app should offer it as a recommendation rather than toggle it per session.

### Cited Findings
- **Windowed-game optimizations.** Microsoft announced them for DX10/DX11 games in windowed or borderless mode, moving them from blt-model to flip-model presentation. — [DirectX DevBlog, Updates in Graphics and Gaming (Feb 2022)](https://devblogs.microsoft.com/directx/updates-in-graphics-and-gaming/)
- **Microsoft Support** says the feature gives lower frame latency and enables Auto HDR and VRR. The path is Settings > System > Display > Graphics > Change default graphics settings, and the game needs a restart. Turning on Auto HDR automatically turns this on, and Auto HDR must be off before it can be turned off. Per-app opt-out exists. — [Microsoft Support: Optimizations for windowed games in Windows 11](https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952)
- **Registry form (community-documented):**
  - Key `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, REG_SZ value `DirectXUserGlobalSettings`, containing e.g. `SwapEffectUpgradeEnable=1;` (0 = off).
  - The related key does not exist until the setting is toggled once.
  - — [ElevenForum tutorial](https://www.elevenforum.com/t/turn-on-or-off-optimizations-for-windowed-games-in-windows-11.4943/)
  - This is NOT Microsoft documentation.
- **Per-app GPU preference:**
  - Key `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`.
  - Value name = the full exe path; REG_SZ data such as `GpuPreference=2;`, where 2 = high performance (typically the dGPU). The trailing semicolon is recommended.
  - Deleting the value reverts to the Windows default.
  - — [Ultimate Systems blog](https://blog.usro.net/2025/04/how-to-set-gpu-priority-via-windows-registry/); [ElevenForum](https://elevenforum.com/t/change-graphics-performance-preference-for-apps-in-windows-11.5675/)
- **Combined per-app strings** such as `AutoHDREnable=1;GpuPreference=2;` appear in the same per-app value; a sign-out may be needed. — [Kapil Arya](https://www.kapilarya.com/?p=27881)
- **Single dGPU caveat.** On a system with only one discrete card, the preference may not resolve as expected. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/6800271)

### Inferences
- **The per-app value is a semicolon-separated key=value list.** When writing `GpuPreference=2;`, the app must parse and preserve any other tokens already there (e.g. `AutoHDREnable`, `SwapEffectUpgradeEnable` per-app opt-out). It should save the original string, or record "absent," for exact restore.
- **GpuPreference values, UNVERIFIED (training knowledge):** 0 = Let Windows decide, 1 = Power saving, 2 = High performance. Windows 11 24H2 also added an explicit "specific GPU" option that may write additional tokens. Read before writing.
- **Make GPU preference persistent, not session-scoped.** Re-applying it each session is harmless, but the game reads it at launch. Setting it after the game starts does nothing until restart, so it belongs in a "per-game profile," not the live boost toggle.
- **VRR and Auto HDR, UNVERIFIED:**
  - Global flags reportedly live in the same `DirectXUserGlobalSettings` string: `VRROptimizeEnable=1;` for the legacy "Variable refresh rate" toggle, `AutoHDREnable=1;` for Auto HDR.
  - No source confirmed `VRROptimizeEnable` this session.
  - The app should read and display these rather than flip them, and link to Settings (`ms-settings:display-advancedgraphics`, UNVERIFIED).

### Gaps
- No Microsoft documentation exists for the UserGpuPreferences string format.
- `VRROptimizeEnable` was not confirmed.
- No measured latency figure for the flip-model upgrade was found.

---

## 7. VBS / Memory Integrity (HVCI): cost, status check, and why the app should only inform

### Takeaway
VBS/HVCI costs roughly 0–10% in games depending on title and CPU, around 5% on average in the HotHardware test, with worst cases on older CPUs. Microsoft itself says gamers may turn off Memory Integrity and Virtual Machine Platform while gaming, but warns the device "may be vulnerable." Turning it back off and on needs reboots. It is a security control and must not be toggled by a boost mode. SysForge should only detect it and inform the user.

### Cited Findings
- **Microsoft's guidance.** Microsoft's "Options to Optimize Gaming Performance in Windows 11" names Memory Integrity and Virtual Machine Platform as settings that can affect gaming. Gamers can turn them off while gaming and back on afterwards, but "if turned off, the device may be vulnerable to threats". VMP is also needed by WSL and Hyper-V. — [Microsoft Support article a255f612](https://support.microsoft.com/en-us/topic/a255f612-2949-4373-a566-ff6f3f474613); reported by [Tom's Hardware](https://www.tomshardware.com/news/microsoft-windows-11-gaming-boost-tips) and [gHacks](https://www.ghacks.net/2022/10/07/microsoft-turn-off-security-features-to-improve-windows-11-gaming-performance/)
- **Tom's Hardware RTX 4090 test:** up to ~10% FPS loss with default VBS, described as a 5–10% drop matching its 2021 results. — [Tom's Hardware, "Default Windows VBS Setting Slows Games Up to 10%"](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090) (only the headline was retrievable via fetch; figures come from the search summary)
- **Tom's Hardware 2021:** VRMark lost 3% on an i7-11700K and 7.5% on an i7-10700K; 3DMark showed little variance. — [Tom's Hardware 2021 benchmarks](https://www.tomshardware.com/news/windows-11-gaming-benchmarks-performance-vbs-hvci-security)
- **PCWorld:** most games were within margin of error; the worst was Counter-Strike at about 6%. — [PCWorld](https://www.pcworld.com/article/541137/tested-does-windows-11-nuke-gaming-performance.html)
- **HotHardware:** about a 5% average FPS uplift with VBS off across 15 titles at 1080p and 1440p. — [HotHardware](https://hothardware.com/news/default-windows-setting-choke-game-performance-on-flagship-gpus)
- **TechSpot:** worst cases near 30% on older CPUs (1st-gen Ryzen, 10th-gen Intel). — [TechSpot](https://www.techspot.com/news/97963-default-windows-setting-can-restrict-gaming-performance-up.html)
- **PC Gamer:** some prebuilt Windows 11 PCs ship with VBS on by default. — [PC Gamer](https://www.pcgamer.com/windows-11-pcs-can-hobble-gaming-performance)

### Inferences
- **Status check, UNVERIFIED (training knowledge) for the exact names:**
  - Read-only WMI query `SELECT * FROM Win32_DeviceGuard` in namespace `root\Microsoft\Windows\DeviceGuard`.
  - `VirtualizationBasedSecurityStatus`: 0 = off, 1 = configured but not running, 2 = running.
  - `SecurityServicesRunning` array: contains 2 when HVCI is running.
  - Registry, read-only: `HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity\Enabled`.
  - msinfo32's "Virtualization-based security" rows show the same data.
- **Why inform only:**
  1. The brief rules out disabling security features.
  2. Changes need a reboot, so they cannot be a live toggle.
  3. Disabling Memory Integrity exposes the kernel to vulnerable or malicious drivers, and Microsoft attaches a vulnerability warning.
  4. Some anti-cheat systems (e.g. FACEIT, Vanguard) and enterprise policies require VBS/HVCI. This point is UNVERIFIED.

  The app should show "VBS: running; expected impact 0–10% depending on game" with a link to Windows Security > Core isolation (`windowsdefender://coreisolation`, UNVERIFIED URI) and the Microsoft article.

### Gaps
- No 2025–2026 benchmark on Windows 11 24H2/25H2 with Core Ultra or Zen 5 CPUs was found. Newer CPUs with MBEC/GMET are expected to show lower overhead, but this is unconfirmed this session.

---

## 8. Game Mode, Game DVR/Game Bar, fullscreen optimizations, Nagle (TcpAckFrequency/TCPNoDelay), NetworkThrottlingIndex, mouse polling: placebo or not

### Takeaway
- **Game Mode:** keep it ON. Small, game-dependent effects, mostly on 1% lows, sometimes negative in CPU-bound titles. Mixed evidence.
- **Game DVR background recording:** can cost performance while recording, but it is a user feature. Inform only.
- **Fullscreen-optimizations opt-out (`DISABLEDXMAXIMIZEDWINDOWEDMODE`):** largely obsolete with flip-model / windowed optimizations.
- **Nagle tweaks:** placebo for most games, which use UDP.
- **NetworkThrottlingIndex:** legacy MMCSS setting with no evidence of benefit.
- **Mouse polling:** hardware/driver setting the app cannot meaningfully change.

None of these should be part of the default Game Boost.

### Cited Findings
- **Game Mode / slider independence.** Game Mode operates independently of the power slider. — [Microsoft Learn power slider](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/customize-power-slider)
- **MakeUseOf test (via summary).** Disabling Game Mode raised average FPS up to 5.7% and 1% lows up to 13% in two of three games on one AM4 system. Three games on one system cannot establish a rule. — [WindowsForum summary](https://windowsforum.com/windows-news.4/windows-11-game-mode-can-hurt-cpu-bound-fps-in-some-games.441277/); [windowsnews.ai](https://windowsnews.ai/article/windows-11-game-mode-can-hurt-performance-in-cpu-heavy-games-tests-show-try-this-alternative.441277)
- **iGeeksBlog test:** Cyberpunk 2077 (GPU-bound) 1% low unchanged (61.7 off vs 62.1 on). CS2 1% lows rose from 142.3 to 154.6 with Game Mode on. — [iGeeksBlog](https://www.igeeksblog.com/turning-off-windows-game-mode-improved-gaming-performance/)
- **Conflict.** Sources disagree on whether Game Mode helps or hurts CPU-bound titles; attributions across aggregator write-ups are inconsistent. — [WindowsForum](https://windowsforum.com/news/windows-11-game-mode-raises-1-lows-not-average-fps.437707/) vs [WindowsForum CPU-bound article](https://windowsforum.com/windows-news.4/windows-11-game-mode-can-hurt-cpu-bound-fps-in-some-games.441277/)
- **Flip-model upgrade.** Optimizations for windowed games move DX10/11 games to flip model, with lower latency and VRR/Auto HDR support. This is the main reason the old "disable fullscreen optimizations" advice is outdated. — [Microsoft Support](https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952); [DirectX DevBlog](https://devblogs.microsoft.com/directx/updates-in-graphics-and-gaming/)
- **W11Boost** recommends enabling MPO on NVIDIA so borderless windowed matches fullscreen speed. This is a community claim. — [felikcat/W11Boost](https://github.com/felikcat/W11Boost)

### Inferences (UNVERIFIED registry details from training knowledge)
- **Game Mode:** `HKCU\Software\Microsoft\GameBar\AutoGameModeEnabled` (DWORD 1/0). Recommend leaving it on, and only read it.
- **Game DVR:** `HKCU\System\GameConfigStore\GameDVR_Enabled` and `HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\AppCaptureEnabled`. Background recording ("record what happened") is the only part with a plausible cost. Inform rather than change.
- **Fullscreen optimizations opt-out:** `HKCU\Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers`, value name = exe path, data `~ DISABLEDXMAXIMIZEDWINDOWEDMODE`. This disables FSO per app, which can lose VRR/Auto HDR and the flip-model benefits. Offer it only as a per-game troubleshooting toggle. Restore by deleting the token or value, preserving other compat flags such as `HIGHDPIAWARE` or `RUNASADMIN`.
- **Nagle:** `TcpAckFrequency=1` / `TCPNoDelay=1` under `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{GUID}` affect TCP only. Most real-time game netcode uses UDP, so this is placebo for most games. It also needs admin and a reboot or adapter reset.
- **NetworkThrottlingIndex:** `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\NetworkThrottlingIndex` is a Vista-era MMCSS setting. No modern evidence of benefit was found.
- **Mouse polling** is set in mouse firmware or vendor software. Windows has no general API for it, so it is out of scope.

### Gaps
- No Digital Foundry or Gamers Nexus controlled tests of Game Mode, FSO, Nagle or NetworkThrottlingIndex on Windows 11 24H2 were retrieved.
- Game DVR background-recording cost was not measured in the sources found.

---

## 9. Detecting the running game (to auto-apply priority, QoS, profiles)

### Takeaway
No single documented "is a game running" API was found in this session. A robust approach combines several heuristics:
- Foreground window that is fullscreen or borderless covering the monitor.
- The process loads D3D/Vulkan/DXGI.
- The exe path lies under a known library root (Steam, Epic, GOG, Xbox).
- It is a child of a known launcher.
- A user allow-list.

### Cited Findings
- **Windows' own detection.** Windows auto-detects games for Game Mode and the windowed-game optimizations (which apply to DX10/11 games), so the OS has its own game list, though it is not exposed publicly. — [Microsoft Support: Optimizations for windowed games](https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952)
- **Timer-resolution side signal.** Windows 11 treats occluded, minimized or non-audible window-owning processes differently for timer resolution. A booster's settings likewise matter mainly for the visible foreground process. — [Microsoft Learn: timeBeginPeriod](https://learn.microsoft.com/en-us/windows/win32/api/timeapi/nf-timeapi-timebeginperiod)

### Inferences (UNVERIFIED implementation details from training knowledge)
- **Foreground detection:**
  1. Hook foreground changes with `SetWinEventHook(EVENT_SYSTEM_FOREGROUND, ...)` (no polling needed), then `GetForegroundWindow` → `GetWindowThreadProcessId`.
  2. Compare `GetWindowRect` with `MonitorFromWindow` + `GetMonitorInfo` rcMonitor to detect fullscreen or borderless.
  3. `SHQueryUserNotificationState` returns `QUNS_RUNNING_D3D_FULL_SCREEN` (3) for exclusive fullscreen D3D apps, and `QUNS_BUSY` (2) for fullscreen apps or presentation mode. This is a documented, cheap signal.
- **Library roots:**
  - Steam: `HKCU\Software\Valve\Steam\SteamPath`, then `steamapps\libraryfolders.vdf` for additional libraries; games live under `steamapps\common\`.
  - Epic: manifests in `%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\*.item` (JSON with `InstallLocation`, `LaunchExecutable`).
  - GOG: `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id>\path`/`exe`.
  - Xbox/Game Pass: under the `XboxGames` folder, or packaged apps.
- **Launcher children:** parent PIDs from `CreateToolhelp32Snapshot` (`PROCESSENTRY32W.th32ParentProcessID`), with parents `steam.exe`, `EpicGamesLauncher.exe`, `GalaxyClient.exe`, `Battle.net.exe`, `EADesktop.exe`, `RiotClientServices.exe`. Exclude the launchers themselves and helpers such as `UnityCrashHandler64.exe`, `CrashReportClient.exe`, `steamwebhelper.exe`, `EasyAntiCheat*.exe`.
- **Process-start notification:** WMI `Win32_ProcessStartTrace` (needs admin) or polling every 2–5 seconds.
- **Apply and restore:** apply on detection; restore when the process exits, using a `WaitForSingleObject` on the process handle opened with `SYNCHRONIZE`.

### Gaps
- No authoritative source was retrieved for launcher manifest formats or `SHQueryUserNotificationState` semantics on 24H2.

---

## 10. Notifications: Do Not Disturb / Focus during play

### Takeaway
There is a documented WinRT API, `Windows.UI.Shell.FocusSessionManager`, which can start or end Focus sessions. However, `TryStartFocusSession` and `DeactivateFocus` are Limited Access Features that need an unlock token from Microsoft. The legacy registry value `NOC_GLOBAL_SETTING_TOASTS_ENABLED` reportedly no longer works reliably on 24H2. Windows 11 already auto-enables DND when gaming via its "turn on do not disturb automatically when playing a game" rule. So SysForge should:
- read `IsFocusActive` (no token needed);
- request a LAF token if it wants to control Focus;
- otherwise point the user to the built-in automatic rule.

### Cited Findings
- **The API.** `FocusSessionManager` "provides a programmatic way to read and manipulate the state of Focus". It has `GetDefault()`, `IsSupported`, `IsFocusActive`, `GetSession(id)`, `TryStartFocusSession()`, `TryStartFocusSession(DateTime)`, `DeactivateFocus()` and the `IsFocusActiveChanged` event. It was introduced in 10.0.23504 (UniversalApiContract v15), with docs monikers for 22621/23H2/26100. — [Microsoft Learn: FocusSessionManager](https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager)
- **Limited Access Feature.** `TryStartFocusSession` and `DeactivateFocus` "are part of a Limited Access Feature"; an unlock token must be requested through Microsoft's LAF form. — [Microsoft Learn: FocusSessionManager](https://learn.microsoft.com/en-us/uwp/api/windows.ui.shell.focussessionmanager)
- **Registry approach unreliable.** A Microsoft Q&A poster reports that setting `NOC_GLOBAL_SETTING_TOASTS_ENABLED` has no effect. Forum posts say older registry keys no longer work on Windows 11 24H2, and the state is persisted in CloudStore data. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/a/12428433); [ElevenForum thread](https://www.elevenforum.com/t/help-to-find-registry-key-that-turns-off-notification-on-w11-24h2.25353/latest)
- **Focus depends on Clock.** Focus sessions depend on the Clock app. If DND was already on before a session started, it stays on after the session ends. — [ElevenForum Focus tutorial](https://www.elevenforum.com/t/turn-on-or-off-focus-assist-in-windows-11.1351/latest)

### Inferences
- **From Rust**, the `windows` crate exposes `Windows::UI::Shell::FocusSessionManager` (feature `UI_Shell`) for reading `IsSupported` and `IsFocusActive`.
- **Starting a session** requires calling `LimitedAccessFeatures::TryUnlockFeature(featureId, token, attestation)` first. Without a Microsoft-issued token, expect failure.
- **Reversibility:** if the app starts a session, it should end only that session (`GetSession(id)` → End) rather than `DeactivateFocus()`, so a user-started Focus is not killed.
- **Windows 11 automatic DND rule, UNVERIFIED (training knowledge):** Settings > System > Notifications > "Turn on do not disturb automatically" > "When playing a game". It is driven by full-screen and game detection. Offering a deep link (`ms-settings:notifications`) is the zero-risk option.

### Gaps
- No public documentation of the LAF feature ID or token approval criteria for FocusSessionManager was found.
- No documented registry key for DND on 24H2/25H2 was found.

---

## 11. Measured benchmarks of "game booster" apps (Razer Cortex, etc.)

### Takeaway
The only controlled booster benchmark found (gHacks, 2015) showed no measurable difference: results were within ±0.3% of default. The vendor claims core prioritization and CPU-sleep disabling but publishes no measurements, and user reports range from "+10 FPS" to "FPS tanked." No modern (2023–2026) independent controlled test of Cortex or similar boosters was found. SysForge should market Game Boost as "reduce interference and ensure max performance mode," not "+X FPS," and should include a built-in A/B measurement (e.g. PresentMon) so users see real effects.

### Cited Findings
- **gHacks results:** 3DMark Fire Strike 3072 (Cortex) vs 3074 (default); Sky Diver 9293 vs 9262. The authors say gains may appear on older hardware, but manually closing programs achieves the same. — [gHacks](https://www.ghacks.net/2015/05/23/do-game-boosters-improve-pc-gaming-performance/)
- **Razer's claims:** Cortex "increases your FPS by managing Windows and non-essential applications," with modes that disable CPU sleep and prioritize the gaming CPU core. — [Razer Cortex booster](https://www.razer.com/cortex/booster)
- **User reports:** one Razer Insider user saw no change; another reported FPS dropping from about 60 to 20–30 with Cortex running in the background. — [Razer Insider: Cortex Boost tanks frame rate](https://insider.razer.com/razer-cortex-39/razer-cortex-boost-tanks-frame-rate-52359); [Razer Insider](https://insider.razer.com/razer-cortex-39/razer-cortex-has-had-a-significant-impact-on-my-computer-s-performance-45153)
- **Tom's Hardware forum:** one user claimed about +10 FPS in CS:GO; a reply argued modern PCs with adequate resources won't see a difference. — [Tom's Hardware forum](https://forums.tomshardware.com/threads/razer-cortex-overclock.2320564)
- **Xbox mode (Windows 11):** reportedly uses less RAM than stock Windows 11, but this does not translate into more gaming performance. — [Notebookcheck](https://notebookcheck.net/Windows-11-Xbox-mode-reportedly-uses-less-RAM-vs-stock-Windows-11-but-it-doesn-t-result-in-more-gaming-performance.1322584.0.html)
- **Recommended practice:** sources recommend testing specific games with frame-time tools (CapFrameX, PresentMon) rather than trusting averages. — [WindowsForum Game Mode article](https://windowsforum.com/news/windows-11-game-mode-raises-1-lows-not-average-fps.437707/)

### Inferences
- **Evidence-ranked priority list for SysForge Game Boost** (all reversible, none disabling security):
  1. Power overlay → Best performance on Balanced machines, saving and restoring the per-source GUID. Documented effect: EPP/PPM bias plus all apps opted out of power throttling. No admin.
  2. Per-game GPU preference `GpuPreference=2;` on hybrid-GPU laptops (persistent per-game profile, HKCU). No admin.
  3. Game process forced to HighQoS (EXECUTION_SPEED off); background allow-list set to EcoQoS + below-normal priority + low memory priority. Restore via ControlMask=0 and the saved priority class. No admin for same-user processes.
  4. Informational checks only: VBS/HVCI status, Game Mode on, windowed optimizations on, Game DVR background recording, Focus/DND auto-rule.
  5. Optional or advanced, off by default: stop WSearch for the session (admin, restore only if the app stopped it); manual standby-list purge (admin).
  6. Do NOT implement:
     - global timer resolution (ineffective since 2004; registry hack needs reboot)
     - Nagle / NetworkThrottlingIndex (placebo; HKLM + reboot)
     - stopping wuauserv (risky)
     - VBS / HVCI / VMP toggles (security)
     - realtime priority
- **Crash-safe restore:** write a journal (JSON) of every change before applying it. Each entry records target, original value, the value the app set, and process identity (PID + creation time). On startup, if a journal exists without a "restored" marker, offer or perform restore. Restore power overlay and services only if the current value still equals what the app set, so it does not clobber user changes made during play.

### Gaps
- No modern independent benchmark of Razer Cortex, MSI Afterburner-style boosters, or Windows 11 "Xbox mode/full-screen experience" with frame-time data beyond the Notebookcheck summary was found.
- No benchmark was found for the combined effect of overlay + QoS changes on Core Ultra laptops.
