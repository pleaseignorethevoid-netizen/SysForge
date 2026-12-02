# Junk Cleaner Categories and Disk-Analysis Features for a Windows 11 Cleaner (SysForge)

Research date: 2026-12-02. Ground truth note: a path-existence probe (read-only `Test-Path`) was run on a live Windows 11 machine reporting **DisplayVersion 26H2, build 26300** (newer than 24H2/25H2). Results of that probe are cited as "[Probe: Win11 26H2 b26300]" — this is first-hand observation, not a web source. Paths are written with environment variables; nothing user-specific is recorded.

Legend used in tables: **Admin** = needs elevation; **Close** = owning app/service must be stopped first; **Regen** = rebuilt automatically.

---

## Q1. Windows system junk: exact paths, admin needs, safety, and the correct way to remove each

### Takeaway
The big, safe system wins are all best removed through Microsoft's own engines (DISM component cleanup, Storage Sense / Disk Cleanup handlers), not by raw file deletion: WinSxS must never be deleted by hand, Windows.old should go through Settings > Storage "Previous Windows installation(s)", and C:\Windows\Installer must only be pruned by registration-aware logic (MSI API), never by bulk delete. Prefetch should NOT be cleaned.

### Cited Findings

**Component store (WinSxS) / Windows Update Cleanup**
- Microsoft: "Don't delete the WinSxS folder"; "Deleting files from the WinSxS folder or deleting the entire WinSxS folder may severely damage your system so that your PC might not boot and make it impossible to update." — [Microsoft Learn: Clean Up the WinSxS Folder](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- Scheduled task `\Microsoft\Windows\Servicing\StartComponentCleanup` runs when idle, waits at least 30 days after an updated component is installed before removing old versions, and has a 1-hour timeout; it can be started with `schtasks.exe /Run /TN "\Microsoft\Windows\Servicing\StartComponentCleanup"`. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- `Dism.exe /online /Cleanup-Image /StartComponentCleanup` (elevated) deletes previous versions immediately (no 30-day grace, no 1-hour timeout). — [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- `Dism.exe /online /Cleanup-Image /StartComponentCleanup /ResetBase` removes all superseded versions; WARNING: "All existing update packages can't be uninstalled after this command is completed." — [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- Microsoft "strongly recommends not disabling component cleanup." `/SPSuperseded` is only documented for the Windows 10 moniker (legacy). — [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- Disk Cleanup "system files" view includes Windows Update Cleanup, Device Driver Packages, Microsoft Defender Antivirus, and Delivery Optimization Files; Windows Update Cleanup and Delivery Optimization Files "can reclaim several gigabytes." — [TechTarget: How to use Disk Cleanup in Windows 11](https://www.techtarget.com/searchenterprisedesktop/tip/How-to-use-Disk-Cleanup-in-Windows-11)
- Automating Disk Cleanup: `cleanmgr /sageset:n` then `cleanmgr /sagerun:n`; selections stored as REG_DWORD `StateFlagsNNNN` under the `VolumeCaches` registry key. — [Microsoft Support KB253597](https://support.microsoft.com/kb/253597); a Japanese guide warns 5+ digit n values get truncated in the value name, so use n ≤ 9999 (conflicts with the popular `65535` tip) — [@IT / ITmedia](https://atmarkit.itmedia.co.jp/ait/articles/2508/15/news016.html)

**Windows.old / upgrade staging folders**
- Microsoft's official removal path on Windows 11: Settings > System > Storage > Cleanup recommendations > check "Previous Windows installation(s)" > Clean up. — [Microsoft Support KB5012334](https://support.microsoft.com/topic/e12f9d84-ad7f-4780-9406-465670157f8e)
- Deleting Windows.old removes the ability to roll back to the previous version. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4357947/windows-old)
- Auto-removal window: Q&A answers say 10 days (matching the rollback period), one comment says 14 days — not settled by an official doc found this session. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4357947/windows-old)
- Storage Sense is off by default and only runs when the user is signed in and online for >10 minutes. — [Microsoft Support: Manage drive space with Storage Sense](https://support.microsoft.com/kb/5000679)
- Disk Cleanup guides advise keeping "Previous Windows installation" files until sure you won't roll back. — [TechTarget](https://www.techtarget.com/searchenterprisedesktop/tip/How-to-use-Disk-Cleanup-in-Windows-11)
- On the probe machine: `C:\$WINDOWS.~BT` and `C:\$WINDOWS.~WS` exist; `C:\Windows.old`, `C:\$GetCurrent`, `C:\$WinREAgent` do not. — [Probe: Win11 26H2 b26300]

**Windows Installer cache (C:\Windows\Installer, $PatchCache$)**
- Microsoft Setup team: deleting a patch that was successfully applied breaks future maintenance installs; only patches that are NOT registered/applicable are deletion candidates; identify them with `msizap.exe G!` (Windows SDK) or a registration-checking script. — [Microsoft DevBlogs: How to Safely Delete Orphaned Patches](https://devblogs.microsoft.com/setup/how-to-safely-delete-orphaned-patches/)
- Related Microsoft post on patch cache space: [The Patch Cache and Freeing Space](https://devblogs.microsoft.com/setup/the-patch-cache-and-freeing-space/) (not fetched; title only).
- `MaxPatchCacheSize` policy caps the percentage of disk the installer may use for its baseline cache (e.g., 20 = 20%); it limits growth, it is not a cleanup command. — [Microsoft Learn: MaxPatchCacheSize](https://learn.microsoft.com/sv-se/windows/win32/msi/maxpatchcachesize)
- Sources conflict on deleting `$PatchCache$`: TheWindowsClub says the patch cache can be removed (consequence: re-download source media to uninstall/repair a patch later) — [TheWindowsClub](https://www.thewindowsclub.com/how-to-clean-up-unused-msi-and-msp-files-from-windows-installer-folder); TechNobezz says "Do not follow older instructions for manually deleting $PatchCache$" — [TechNobezz](https://www.technobezz.com/how-to-safely-manage-space-used-by-the-windows-installer-folder).
- PatchCleaner (third-party) compares WMI-registered MSI/MSP list with files in `%WINDIR%\Installer` and offers "move" instead of delete. — [gHacks](https://www.ghacks.net/?p=117793)
- `C:\Windows\Installer\$PatchCache$` exists on the probe machine. — [Probe: Win11 26H2 b26300]

**Windows Defender scan history / logs**
- BleachBit `windows_defender.xml` targets: `%ProgramData%\Microsoft\Windows Defender\Scans\History\Results\Quick\`, `...\Results\Resource\`, `...\Scans\History\Service\History.Log`, `Detections.log`, `Unknown.Log`, `%ProgramData%\Microsoft\Windows Defender\Support\MPLog-*.log`, `%WinDir%\Temp\MpCmdRun.log`, `%WinDir%\Temp\MpSigStub.log`, `%ProgramData%\Microsoft\Windows Defender\Definition Updates\Backup\`, `...\Definition Updates\Updates\`, and `%ProgramData%\Microsoft\Windows Defender\Quarantine` (no warning text in the definition). — [BleachBit windows_defender.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/windows_defender.xml)
- Users report `PermissionError: [WinError 5] Access is denied` when BleachBit cleans Defender scan-history files (files locked by the running service / tamper protection). — [Microsoft Tech Community](https://techcommunity.microsoft.com/discussions/windowsinsiderprogram/cannot-clean-windefender-files-/4405607)
- `%ProgramData%\Microsoft\Windows Defender\Scans\History` returned "Access is denied" even to existence-check from a non-elevated process on the probe machine. — [Probe: Win11 26H2 b26300]
- Disk Cleanup itself exposes a "Microsoft Defender Antivirus" category (Microsoft-sanctioned subset). — [TechTarget](https://www.techtarget.com/searchenterprisedesktop/tip/How-to-use-Disk-Cleanup-in-Windows-11)

**Prefetch — do NOT clean**
- A Microsoft employee's archived blog calls periodic cleaning of Prefetch a bad idea; Windows simply recreates the files. — [Microsoft Learn archive: misinformation and the prefetch flag](https://learn.microsoft.com/en-nz/archive/blogs/ryanmy/misinformation-and-the-the-prefetch-flag)
- Windows 8+ (incl. Windows 11) keeps up to 1,024 `.pf` files and evicts oldest first (citing Microsoft's incident response team); deleting Prefetch caused a noticeable app-launch delay in Windows Latest's own test. — [Windows Latest, 2026-10-26](https://www.windowslatest.com/2026/10/26/microsoft-explains-why-deleting-prefetch-can-slow-down-windows-11-as-its-designed-to-speed-up-app-launches/)
- Prefetch is distinct from SysMain (renamed SuperFetch). — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/3249802/windows-10-prefetch-and-superfetch); also [How-To Geek myths](https://www.howtogeek.com/173648/10-windows-tweaking-myths-debunked/)

**WinGet / Microsoft Store**
- WinGet logs default to `%LOCALAPPDATA%\Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir`; `winget --info` prints the actual path; when the folder exceeds 100 files the oldest are deleted (no time-based removal, not configurable). — [Microsoft Learn: WinGet troubleshooting](https://learn.microsoft.com/en-us/windows/package-manager/winget/troubleshooting)
- WinGet settings live at `...\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\settings.json` (do NOT delete). — [winget-cli Settings.md](https://github.com/microsoft/winget-cli/blob/master/doc/Settings.md)
- No authoritative source found for a `%TEMP%\WinGet` download cache (see Gaps).

**Explorer thumbnails / MRU (BleachBit windows_explorer.xml)**
- Thumbnail cache `%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache*.db` — BleachBit terminates and restarts `explorer.exe` to clean it ("This will restart Windows Explorer"). — [BleachBit windows_explorer.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/windows_explorer.xml)
- Recent items `%APPDATA%\Microsoft\Windows\Recent\*.lnk`, `...\Recent\AutomaticDestinations\*.automaticDestinations-ms`, `...\Recent\CustomDestinations\*customDestinations-ms` — warning: "This option will reset pinned locations in Quick Access to their defaults." — [BleachBit windows_explorer.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/windows_explorer.xml)
- Shellbags (`HKCU\Software\Microsoft\Windows\Shell\Bags`, `BagMRU`, and `Local Settings` equivalents) — warning: "This will reset the position of desktop icons." — [BleachBit windows_explorer.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/windows_explorer.xml)

**Paths confirmed present on the probe machine (existence only)** — [Probe: Win11 26H2 b26300]
- `%SystemRoot%\Logs\WindowsUpdate`, `%SystemRoot%\Logs\CBS`, `%SystemRoot%\Logs\DISM`, `%SystemRoot%\LiveKernelReports`, `%SystemRoot%\Panther`, `%SystemRoot%\Prefetch`, `%SystemRoot%\SoftwareDistribution\Download`, `%SystemRoot%\System32\FNTCACHE.DAT`, `%SystemRoot%\Minidump`, `%SystemRoot%\Temp`, `%ProgramData%\Microsoft\Windows\WER\ReportQueue`, `%ProgramData%\Microsoft\Windows\WER\ReportArchive`, `%ProgramData%\USOShared\Logs`, `%ProgramData%\Package Cache`, `%LOCALAPPDATA%\D3DSCache`, `%LOCALAPPDATA%\Microsoft\Windows\INetCache`, `%LOCALAPPDATA%\CrashDumps`, `%LOCALAPPDATA%\Temp`, `%LOCALAPPDATA%\Packages\Microsoft.WindowsStore_8wekyb3d8bbwe\LocalCache`.
- Access-denied to a non-elevated probe (=> require admin / service-owned): `%SystemRoot%\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization`, `%SystemRoot%\ServiceProfiles\LocalService\AppData\Local\FontCache`, `%ProgramData%\Microsoft\Windows Defender\Scans\History`.
- Not present on probe: `%SystemRoot%\SoftwareDistribution\DeliveryOptimization`, `%SystemRoot%\Logs\dosvc`, `%SystemRoot%\MEMORY.DMP`, `%LOCALAPPDATA%\Microsoft\Windows\WER`.
- WebView2 user-data folders found as `EBWebView` under app folders, e.g. `%LOCALAPPDATA%\Packages\Microsoft.WindowsStore_8wekyb3d8bbwe\LocalState\EBWebView`, `%LOCALAPPDATA%\Packages\MicrosoftWindows.Client.CBS_cw5n1h2txyewy\LocalState\EBWebView`, `%LOCALAPPDATA%\com.epicgames.eglv2\EBWebView`. — [Probe: Win11 26H2 b26300]

### Inferences
Implementation-ready system category table (rows combine the cited facts above with standard Windows behavior; rows marked † are NOT backed by a fetched source this session — verify before shipping):

| Category | Path / pattern | Admin | Close/stop | Safety / what is lost | Recommended method |
|---|---|---|---|---|---|
| Component store | `%SystemRoot%\WinSxS` | Yes | — | Manual delete bricks OS; /ResetBase blocks uninstall of current updates | `DISM /Online /Cleanup-Image /StartComponentCleanup` (default); `/ResetBase` as opt-in "advanced" with warning; `/AnalyzeComponentStore` for preview† |
| Previous Windows install | `%SystemDrive%\Windows.old` | Yes | — | Loses rollback (≈10-day window) | Prefer Storage Sense/cleanmgr handler "Previous Installations" via `cleanmgr /sagerun` or open Settings page. Raw `takeown /F C:\Windows.old /R /A /D Y` + `icacls C:\Windows.old /grant *S-1-5-32-544:F /T /C` + `rd /s /q` works† but is the fallback only (slow, reparse points/ACL edge cases) |
| Upgrade staging | `%SystemDrive%\$WINDOWS.~BT`, `$WINDOWS.~WS`, `$GetCurrent`, `$WinREAgent`† | Yes | No upgrade in progress | Breaks an in-flight/pending feature update or rollback | Use cleanmgr "Temporary Windows installation files" handler†; only delete raw if no pending reboot (check `HKLM\...\Component Based Servicing\RebootPending`†) |
| Windows Update downloads | `%SystemRoot%\SoftwareDistribution\Download\*` | Yes | Stop `wuauserv` and `bits`† | Re-download; never mid-update | Stop services → delete contents → restart |
| Delivery Optimization cache | `%SystemRoot%\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache`† | Yes | DoSvc | Peers lose your seeds; regenerates | `Delete-DeliveryOptimizationCache -Force` PowerShell cmdlet† or cleanmgr "Delivery Optimization Files" |
| WU / CBS / DISM logs | `%SystemRoot%\Logs\WindowsUpdate\*.etl`, `%SystemRoot%\Logs\CBS\*.log, *.cab`, `%SystemRoot%\Logs\DISM\dism.log` | Yes | Skip locked `CBS.log` | Loses troubleshooting history; small (MBs) | Delete files older than N days only, skip in-use |
| Setup logs | `%SystemRoot%\Panther\*` , `%SystemRoot%\inf\setupapi*.log`† | Yes | — | Loses setup diagnostics; trivial size | Optional, off by default |
| Live Kernel Reports | `%SystemRoot%\LiveKernelReports\**\*.dmp` | Yes | — | Loses GPU/driver hang dumps (can be GBs: WATCHDOG/*.dmp†) | Show size; offer delete >N days |
| Crash dumps | `%SystemRoot%\MEMORY.DMP`, `%SystemRoot%\Minidump\*.dmp`, `%LOCALAPPDATA%\CrashDumps\*.dmp` | Yes (system) / No (user) | — | Loses BSOD analysis | Off by default if <7 days old |
| WER | `%ProgramData%\Microsoft\Windows\WER\ReportQueue`, `ReportArchive`, `Temp`†; `%LOCALAPPDATA%\Microsoft\Windows\WER\*` | Yes / No | — | Unsent reports lost | Safe |
| Defender history/logs | see BleachBit list above | Yes + often blocked by Tamper Protection | WinDefend can't be stopped | Loses detection history; Quarantine delete = lose ability to restore false positives | **Do not delete Quarantine or Definition folders.** Prefer Defender's own retention (`Set-MpPreference -ScanPurgeItemsAfterDelay`†). Expose only MPLog/MpCmdRun logs |
| Font cache | `%SystemRoot%\ServiceProfiles\LocalService\AppData\Local\FontCache\*`, `%SystemRoot%\System32\FNTCACHE.DAT` | Yes | Stop `FontCache` (and `FontCache3.0.0.0` if present†) | Fixes corrupted font rendering; rebuilt on reboot; zero space benefit | Repair tool, not junk |
| DirectX shader cache | `%LOCALAPPDATA%\D3DSCache` | No | Close games | First-launch stutter while recompiling | cleanmgr "DirectX Shader Cache" handler† or delete |
| GPU vendor shader caches | `%LOCALAPPDATA%\NVIDIA\DXCache`, `\GLCache`†; `%ProgramData%\NVIDIA Corporation\NV_Cache`†; `%LOCALAPPDATA%\AMD\DxCache`, `DxcCache`, `VkCache`†; `%LOCALAPPDATA%\Intel\ShaderCache`† | No/Yes | Close games | Stutter until rebuilt | Optional |
| Driver installer leftovers | `%SystemDrive%\NVIDIA\`, `%ProgramData%\NVIDIA Corporation\Downloader\`, `%SystemDrive%\AMD\`, `%SystemDrive%\Intel\` (extracted packages)† | Yes | Installer not running | Re-download to reinstall; can be 1–3 GB | Safe after install completes; never delete `%ProgramFiles%\NVIDIA*` |
| Old driver packages | DriverStore (`%SystemRoot%\System32\DriverStore\FileRepository`) | Yes | — | Never raw-delete | Only via `pnputil /enum-drivers` + `pnputil /delete-driver oemNN.inf` for non-current versions†, or cleanmgr "Device Driver Packages" |
| Windows Installer orphans | `%SystemRoot%\Installer\*.msi, *.msp` not registered | Yes | — | Deleting registered ones breaks repair/patch/uninstall | Enumerate registered products/patches via MSI API (`MsiEnumProductsEx`/`MsiEnumPatchesEx`/`MsiGetPatchInfoEx`†); **move** orphans to a quarantine folder, never delete in v1 |
| `$PatchCache$` | `%SystemRoot%\Installer\$PatchCache$` | Yes | — | Contested; later patch uninstall/repair may need source media | Off by default, "Expert" flag, or recommend `MaxPatchCacheSize` policy |
| Package Cache (VS/.NET bundles) | `%ProgramData%\Package Cache` | Yes | — | **Do not clean** — Burn bundles need it for repair/uninstall† | Report size only |
| Prefetch | `%SystemRoot%\Prefetch\*.pf` | Yes | — | Slower app launches; self-limits to 1,024 | **Never clean** (show explanation) |
| Thumbnail cache | `%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db`, `iconcache_*.db` | No | Restart Explorer (files locked) | Rebuilt; slow first browse of photo folders | Use cleanmgr "Thumbnails" handler or kill/restart explorer |
| INetCache (IE/legacy WinINet) | `%LOCALAPPDATA%\Microsoft\Windows\INetCache\IE`, `\Low`† | No | — | Used by WinINet apps and Office; regenerates | Safe; IE11 itself retired, but WinINet still in use† |
| UWP app web caches | `%LOCALAPPDATA%\Packages\*\AC\INetCache`, `*\AC\INetCookies`†, `*\LocalCache` (Store) | No | Close app | Cookies = sign-out; only INetCache is cache | Clean INetCache only by default |
| WebView2 caches | `<app user-data>\EBWebView\Default\Cache`, `Code Cache`, `GPUCache` (Chromium layout) | No | Host app must be closed (profile locked) | Regenerates | Detect `EBWebView` dirs; clean cache subfolders only, never `Local Storage`/`IndexedDB`/`Cookies` by default |
| Windows Temp | `%SystemRoot%\Temp\*`, `%TEMP%\*` | Yes / No | Skip in-use and <24h old | Active installers break if their temp is removed | Age filter ≥24–48 h (Storage Sense uses "temporary files apps aren't using") |
| Store / WinGet logs | `...\DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir\*.log` | No | — | Self-limited to 100 files → trivial | Optional |

- Order of preference for SysForge's system cleaning engine: (1) call Microsoft handlers (DISM, cleanmgr `/sagerun`, PowerShell cmdlets) for WinSxS, Windows.old, DO cache, driver packages; (2) raw delete only for plain caches/logs with age filters and lock-skipping.
- The probe machine reports 26H2 (build 26300), so the app's "supported" matrix should include 26H2 in addition to 24H2/25H2.

### Gaps
- No official Microsoft doc fetched that states the exact Windows.old auto-delete day count on 24H2+/26H2 (10 vs 14 days conflict in Q&A).
- Raw `takeown`/`icacls` Windows.old procedure, `Delete-DeliveryOptimizationCache`, `Set-MpPreference -ScanPurgeItemsAfterDelay`, `DISM /AnalyzeComponentStore`, `pnputil /delete-driver`, FontCache service names, LiveKernelReports typical sizes, and `%ProgramData%\Package Cache` "do not delete" guidance are from general knowledge and were not verified against a fetched source this session.
- Exact Delivery Optimization cache subfolder name on 24H2+ not confirmed (folder access-denied to the non-elevated probe).
- WinGet download cache location (`winget` temp) not confirmed by any source; a Q&A mentions `winget clean` but this subcommand was not verified in official docs.
- Whether Storage Sense itself removes Windows.old on the rollback schedule is unconfirmed.

---

## Q2. Application caches: exact paths and safety

### Takeaway
Electron/Chromium-based apps (Discord, Slack, Teams, VS Code, Spotify, launchers) all share the same safe-to-delete subfolders — `Cache`, `Code Cache`, `GPUCache`, `DawnCache`/`DawnGraphiteCache`/`DawnWebGPUCache`, `Crashpad`, `logs` — and the same unsafe ones (`Local Storage`, `IndexedDB`, `Cookies`, `Session Storage`). A generic "Chromium-profile cache cleaner" applied to a registry of app roots covers most apps; the app must be closed.

### Cited Findings
- **New Teams**: cache at `%userprofile%\appdata\local\Packages\MSTeams_8wekyb3d8bbwe\LocalCache\Microsoft\MSTeams` — quit Teams, delete all contents, restart (or Settings > Apps > Reset). **Classic Teams**: `%appdata%\Microsoft\Teams`. Microsoft warns clearing cache does NOT fix missing chats/channels and "deletes the diagnostic logs that are needed to find the cause"; restart after clear is slower because cache is rebuilt. — [Microsoft Learn: Clear the Teams client cache (updated 2026-09-14)](https://learn.microsoft.com/en-us/troubleshoot/microsoftteams/teams-administration/clear-teams-cache)
- **Discord** base dirs: `%APPDATA%\discord`, `discordptb`, `discordcanary`, `discorddevelopment`. Cache option: `Cache`, `Code Cache`, `GPUCache`, `Network Persistent State` — note "This also clears favorited GIFs." Cookies option (`Cookies`, `Cookies-journal`, `Preferences`) logs you out. — [BleachBit discord.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/discord.xml)
- **VS Code family** bases: `%AppData%\Code`, `Cursor`, `Windsurf`, `Windsurf - Next`, `VSCodium`, `Antigravity`, `Devin`, `Devin - Next`. Cache subfolders: `blob_storage`, `Cache`, `CachedConfigurations`, `CachedData`, `CachedExtensionVSIXs`, `CachedProfilesData`, `Code Cache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `GPUCache`, `Partitions\*\{DawnGraphiteCache,DawnWebGPUCache,GPUCache}`, `Network\Network Persistent State`; crash reports `Crashpad\`; logs `logs\`; backup `User\History\` (local file history — user data, risky). — [BleachBit vscode.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/vscode.xml)
- BleachBit ships Windows-relevant cleaners for: adobe_reader, brave, chromium, discord, firefox, google_chrome, internet_explorer, java, libreoffice, microsoft_edge, microsoft_office, opera, slack, teamviewer, vivaldi, vlc, vscode, windows_defender, windows_explorer, windows_media_player, waterfox, librewolf, among others. — [BleachBit cleaners directory](https://github.com/bleachbit/bleachbit/tree/master/cleaners)
- CleanerML is BleachBit's XML cleaner language; contributions go to github.com/bleachbit/cleanerml. — [BleachBit docs: CleanerML](https://docs.bleachbit.org/cml/cleanerml.html); BleachBit can also import winapp2.ini — [BleachBit docs: winapp2.ini](https://docs.bleachbit.org/doc/winapp2ini.html)
- Winapp2.ini (community database used by CCleaner/BleachBit) is ~1.8 MB of definitions; only browser sections could be read this session. — [Winapp2.ini](https://github.com/MoscaDotTo/Winapp2)
- Paths confirmed present on the probe machine: `%APPDATA%\discord`, `%ProgramFiles(x86)%\Steam\appcache\httpcache`, `%ProgramFiles(x86)%\Steam\steamapps\shadercache`, `%ProgramFiles(x86)%\Steam\depotcache`, `%ProgramFiles(x86)%\Steam\logs`, `%ProgramFiles(x86)%\Steam\dumps`, `%LOCALAPPDATA%\Steam\htmlcache`, `%APPDATA%\Code\Cache`, `%APPDATA%\Code\CachedData`, `%APPDATA%\Code\logs`, `%USERPROFILE%\.cargo\registry\cache`, `%LOCALAPPDATA%\Microsoft\Office\16.0\Wef`, `%LOCALAPPDATA%\com.epicgames.eglv2\EBWebView` (new Epic launcher WebView2 profile). Not present (app not installed or different path): Spotify, Epic `Saved\webcache`, Battle.net, EA, Ubisoft, Zoom, Slack, npm, pip, NuGet, Gradle, Yarn, pnpm, Java, NVIDIA, AMD, Intel paths listed below. — [Probe: Win11 26H2 b26300]

### Inferences
Implementation table (cited rows: Teams, Discord, VS Code. Rows marked † are standard vendor locations from general knowledge, not verified by a fetched source or the probe):

| App | Root | Safe cache targets | Never by default | Close app? |
|---|---|---|---|---|
| New Teams | `%LOCALAPPDATA%\Packages\MSTeams_8wekyb3d8bbwe\LocalCache\Microsoft\MSTeams` | `EBWebView\*\{Cache,Code Cache,GPUCache}`†; whole folder per MS (= reset: loses settings) | logs if user is troubleshooting | Yes |
| Classic Teams (retired) | `%APPDATA%\Microsoft\Teams` | `Cache, Code Cache, GPUCache, blob_storage, tmp`† | — | Yes; flag "legacy" |
| Discord | `%APPDATA%\discord*` | `Cache, Code Cache, GPUCache` | `Cookies, Local Storage` | Yes (tray too) |
| Slack | `%APPDATA%\Slack`† or MSIX `%LOCALAPPDATA%\Packages\91750D7E.Slack_8she8kybcnzg4\LocalCache\Roaming\Slack`† | `Cache, Code Cache, GPUCache, Service Worker\CacheStorage`† | `Local Storage, IndexedDB, Cookies` | Yes |
| Zoom | `%APPDATA%\Zoom\data`†, `%APPDATA%\Zoom\logs`† | logs, `data\*\*.tmp`† | `data\*.db` (settings/meetings)† | Yes |
| Spotify | `%LOCALAPPDATA%\Spotify\Storage`†, `%LOCALAPPDATA%\Spotify\Data`†; Store version under `%LOCALAPPDATA%\Packages\SpotifyAB.SpotifyMusic_zpdnekdrzrea0\LocalCache\Spotify\Data`† | Storage/Data = streaming cache (often GBs) | offline downloads (also in Storage — warn user)† | Yes |
| VS Code family | `%APPDATA%\{Code,Cursor,Windsurf,VSCodium,...}` | list above + `logs`, `Crashpad` | `User\History`, `User\globalStorage`, `User\workspaceStorage`† | Yes |
| Steam | `%ProgramFiles(x86)%\Steam` (+ library folders from `steamapps\libraryfolders.vdf`†) | `appcache\httpcache`, `logs`, `dumps`, `%LOCALAPPDATA%\Steam\htmlcache`, `steamapps\shadercache\<appid>` (per game; stutter until rebuilt), `depotcache` (manifests; redownloaded)† | `steamapps\common`, `userdata`, `config` | Yes (Steam shutdown) |
| Epic Games Launcher | `%LOCALAPPDATA%\EpicGamesLauncher\Saved\webcache*`†, `Saved\Logs`†; new launcher WebView2 at `%LOCALAPPDATA%\com.epicgames.eglv2\EBWebView` (probe) | webcache, logs, EBWebView cache subfolders | `Saved\Config` | Yes |
| Battle.net | `%ProgramData%\Battle.net\Agent\*` old agents†, `%LOCALAPPDATA%\Battle.net\Cache`†, `%ProgramData%\Blizzard Entertainment\Battle.net\Cache`† | Cache, old Agent versions | Agent current version | Yes |
| EA app | `%LOCALAPPDATA%\Electronic Arts\EA Desktop\cache`†, `...\Logs`† | cache, logs | — | Yes |
| Ubisoft Connect | `%ProgramFiles(x86)%\Ubisoft\Ubisoft Game Launcher\cache`†, `logs`† | `cache\http`†, logs | `savegames` | Yes |
| npm | `%LOCALAPPDATA%\npm-cache`† (honor `npm config get cache`) | `_cacache` → prefer `npm cache clean --force`† | — | No |
| pip | `%LOCALAPPDATA%\pip\Cache`† (honor `pip cache dir`) | all; `pip cache purge`† | — | No |
| uv | `%LOCALAPPDATA%\uv\cache`† | `uv cache clean`† | — | No |
| NuGet | `%LOCALAPPDATA%\NuGet\v3-cache`, `%LOCALAPPDATA%\NuGet\plugins-cache`, `%USERPROFILE%\.nuget\packages` (global packages)† | `dotnet nuget locals all --clear`† (global-packages forces re-restore, offline builds break) | — | Close IDEs |
| Cargo | `%USERPROFILE%\.cargo\registry\cache` (probe-confirmed), `registry\src`†, `git\checkouts`† | `cache`, `src` (re-extracted) | `bin`, `config.toml`, `credentials.toml` | No builds running |
| Gradle | `%USERPROFILE%\.gradle\caches`†, `wrapper\dists`† | all (re-download) | `gradle.properties` | Stop daemons (`gradle --stop`)† |
| Yarn | v1: `%LOCALAPPDATA%\Yarn\Cache`†; Berry: `%LOCALAPPDATA%\Yarn\Berry\cache`† | `yarn cache clean`† | — | No |
| pnpm | store `%LOCALAPPDATA%\pnpm\store`† (honor `pnpm store path`) | `pnpm store prune` only† — raw delete breaks hardlinked `node_modules` | — | No |
| Office | `%LOCALAPPDATA%\Microsoft\Office\16.0\OfficeFileCache`† (OneDrive/SharePoint upload cache — **unsynced edits risk**), `%LOCALAPPDATA%\Microsoft\Office\16.0\Wef` (add-in cache, probe-confirmed) | Wef (add-ins re-download) | OfficeFileCache unless upload queue empty | Yes |
| Adobe | `%APPDATA%\Adobe\Common\Media Cache Files`†, `Media Cache`† | Media cache (Premiere/AE regenerate) | — | Yes |
| Java | `%USERPROFILE%\AppData\LocalLow\Sun\Java\Deployment\cache`† | all (Java Web Start/applets – legacy) | — | — |
| NVIDIA | `%SystemDrive%\NVIDIA\`, `%ProgramData%\NVIDIA Corporation\Downloader\`, `%ProgramData%\NVIDIA Corporation\NV_Cache`, `%LOCALAPPDATA%\NVIDIA\DXCache`, `\GLCache`† | all | `%ProgramFiles%\NVIDIA*` | Close games |
| AMD | `%SystemDrive%\AMD\`†, `%LOCALAPPDATA%\AMD\DxCache`, `DxcCache`, `VkCache`† | all | — | Close games |
| Intel | `%SystemDrive%\Intel\` (extracted drivers, may also contain logs)†, `%LOCALAPPDATA%\Intel\ShaderCache`† | extracted packages | — | — |

- Design: implement a data-driven cleaner definition format (own JSON/TOML schema, inspired by CleanerML concepts but not copying files — BleachBit is GPL-3.0 per its XML headers) with fields: `id, label, roots[] (env-var + glob), targets[] (relative globs), excludes[], min_age_days, requires_admin, process_names[] (must not be running), services[] (must be stopped), warning, default_enabled, risk_level`.
- Prefer each tool's own CLI (`npm cache clean`, `pip cache purge`, `dotnet nuget locals`, `pnpm store prune`) when the tool is on PATH; fall back to raw delete only for pure caches.
- Process detection: before cleaning, check `process_names` (e.g., `Discord.exe`, `Code.exe`, `steam.exe`, `ms-teams.exe`†, `Spotify.exe`) and offer "close app" or skip.

### Gaps
- Vendor-official documentation for Spotify, Steam, Epic, Battle.net, EA, Ubisoft, Zoom, Slack, npm/pip/NuGet/cargo/Gradle/Yarn/pnpm, Office, Adobe, Java, NVIDIA, AMD, Intel cache paths was not fetched this session (tool-call budget); the † paths are standard locations from general knowledge and should be verified against vendor docs or BleachBit/Winapp2 entries before shipping.
- Winapp2.ini contents for these apps could not be read (file >1.8 MB; only the first 100 KB was retrieved).
- New Teams process name and its internal EBWebView layout not verified.
- Epic's new `com.epicgames.eglv2` folder (seen on probe) — no documentation found on what it is; appears to be a newer launcher build using WebView2.

---

## Q3. Event log clearing (wevtutil el / cl) — pros and cons

### Takeaway
`wevtutil el` lists channels and `wevtutil cl <log> /bu:<file>.evtx` clears with backup; clearing frees little space (logs are size-capped circular files) but destroys forensic/troubleshooting history and is a classic attacker behavior, so SysForge should make it off by default, require admin, always back up, and prefer shrinking `/ms:` limits instead.

### Cited Findings
- `wevtutil {el | enum-logs}` "Displays the names of all logs." `wevtutil {cl | clear-log} <Logname> [/bu:<Backup>]` "Clears events from the specified event log. The /bu option can be used to back up the cleared events." Example: `wevtutil cl Application /bu:C:\admin\backups\a10306.evtx`. — [Microsoft Learn: wevtutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/wevtutil)
- `/ms:<MaxSize>` sets max log size in bytes; minimum 1,048,576 bytes and sizes are multiples of 64 KB. `/rt:false` = overwrite oldest when full. `wevtutil gl <log>` shows max size and file path; `wevtutil gli <log>` shows status. — [Microsoft Learn: wevtutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/wevtutil)

### Inferences
- Pros: removes noisy history before handing over a PC; can recover tens to a few hundred MB on machines with enlarged log caps.
- Cons: logs are bounded by `/ms` so savings are small; clearing destroys evidence needed for crash/BSOD/update troubleshooting; clearing the Security log writes event 1102 and is flagged by EDR/SIEM as suspicious (general security knowledge, not sourced this session); some channels (analytic/debug) error on `cl` and must be skipped; requires admin.
- Recommended UX: off by default; "Export then clear" using `/bu`; exclude Security by default; offer "reduce maximum log size" via `wevtutil sl <log> /ms:<bytes>` as the space-saving alternative.

### Gaps
- No source fetched quantifying typical total `%SystemRoot%\System32\winevt\Logs` size on Windows 11.
- Event ID 1102/EDR flagging not verified against a fetched source this session.

---

## Q4. Browser privacy cleaning (optional, off by default)

### Takeaway
Chromium history and cookies live in SQLite files inside each profile (cookies moved to `Network\Cookies`); cleaning them requires the browser to be fully closed and signs the user out everywhere. Cache-only cleaning is the safe default; history/cookies/passwords/session must be explicit opt-in with warnings.

### Cited Findings
- Chromium (`%LocalAppData%\Chromium\User Data`; profiles `Default` and `Profile *`) BleachBit targets:
  - Cache: `Cache`, `Code Cache`, `GPUCache`, `DawnCache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `Media Cache`, and base-level `GrShaderCache`, `ShaderCache`, `GraphiteDawnCache`, `GPUPersistentCache`, `component_crx_cache`, `extensions_crx_cache`.
  - Cookies: `Cookies`, `Cookies-journal`, `Network\Cookies`, `Network\Cookies-journal`, `Extension Cookies`, `Network\TransportSecurity`.
  - History: `History`, `History-journal`, `Favicons`, `Archived History`, `DownloadMetadata`, `DIPS`, `Shortcuts`, `Top Sites`, `Visited Links`, `Network Action Predictor`, `Network\Reporting and NEL`, `JumpListIcons*`.
  - Form history: `Web Data`; Session: `Current Session`, `Current Tabs`, `Last Session`, `Last Tabs`, `Sessions`; Site data: `Local Storage`, `IndexedDB`, `Service Worker`, `File System`, `Session Storage`, `databases`.
  - Passwords: `Login Data`, `Login Data For Account` — warning "This option will delete your saved passwords."
  - Sync option: "Delete the sync data and sign out of the browser."
  - Vacuum option runs SQLite VACUUM on Cookies/History/Web Data etc. without removing data. — [BleachBit chromium.xml](https://raw.githubusercontent.com/bleachbit/bleachbit/master/cleaners/chromium.xml)
- Edge cookie DB present at `%LOCALAPPDATA%\Microsoft\Edge\User Data\Default\Network\Cookies`; Firefox profiles at `%APPDATA%\Mozilla\Firefox\Profiles`. — [Probe: Win11 26H2 b26300]

### Inferences
- Browser roots: Chrome `%LOCALAPPDATA%\Google\Chrome\User Data`, Edge `%LOCALAPPDATA%\Microsoft\Edge\User Data` (probe-confirmed), Brave `%LOCALAPPDATA%\BraveSoftware\Brave-Browser\User Data`†, Vivaldi `%LOCALAPPDATA%\Vivaldi\User Data`†, Opera `%APPDATA%\Opera Software\Opera Stable`†. Same relative file names as Chromium apply.
- Firefox (not fetched this session — †): profiles in `%APPDATA%\Mozilla\Firefox\Profiles\<x>`; history+bookmarks share `places.sqlite` (deleting the file also deletes bookmarks — must instead `DELETE FROM moz_historyvisits/moz_places` rows not referenced by `moz_bookmarks`, or skip); cookies `cookies.sqlite`; form history `formhistory.sqlite`; session `sessionstore.jsonlz4` + `sessionstore-backups`; cache is in `%LOCALAPPDATA%\Mozilla\Firefox\Profiles\<x>\cache2` (safe).
- Risks: browser must be closed (SQLite locks + WAL/-journal files; deleting while running corrupts or is overwritten on exit); cookie deletion signs out of all sites and can trigger 2FA re-verification; deleting `Network\TransportSecurity` drops HSTS pins (minor security regression); Chromium cookies are encrypted with app-bound encryption — never read/decrypt, only delete; Sync may re-download history; deleting `Login Data` = password loss.
- Default: cache-only ON; history/cookies/session/form/password OFF with per-item warnings; "keep cookies for sites" allow-list would need SQLite row-level deletion (`DELETE FROM cookies WHERE host_key NOT IN (...)`) instead of file deletion.

### Gaps
- Firefox file details were not verified from a fetched source this session (BleachBit firefox.xml exists but was not read).
- Chromium app-bound cookie encryption specifics not verified this session.

---

## Q5. Disk-analysis feature designs (scan speed, treemap, breakdowns, duplicates, safe delete)

### Takeaway
Fast scanning = direct NTFS MFT parsing when elevated (WizTree's approach; WinDirStat 2.x also "accelerates" elevated NTFS scans) with a fallback to multithreaded `FindFirstFileExW(FindExInfoBasic, FIND_FIRST_EX_LARGE_FETCH)`; visualization = squarified treemap (Bruls/Huizing/van Wijk 2000); duplicates = size grouping → partial hash → full hash with hardlink dedup; deletion = Recycle Bin via the `trash` crate (or IFileOperation directly).

### Cited Findings
- **WizTree speed**: reads the NTFS Master File Table directly instead of walking folders; requires running as administrator; without admin it falls back to standard enumeration; MFT advantage applies to whole local NTFS volumes, folders are normally scanned via the Windows API; FAT/exFAT/network shares are slower. — [WindowsForum: WizTree fast NTFS MFT scans explained](https://windowsforum.com/news/wiztree-fast-ntfs-mft-scans-explained-admin-setup-folder-modes-and-windirstat.447023/) (secondary; points to the official WizTree FAQ at [diskanalyzer.com](https://diskanalyzer.com/download))
- **WinDirStat (current site)**: "Elevate for accelerated local NTFS scans"; supports multiple drives, network shares and MTP devices; treemaps, sunbursts and flame graphs; Largest Files view; duplicate finder comparing content hashes with "optional sparse hashing for probable matches"; logical vs physical size comparison; scan snapshots, CSV/JSON export, change monitoring, cleanup tools. Hash algorithm and treemap algorithm not stated on the page. — [windirstat.net](https://windirstat.net/)
- **FindFirstFileExW**: `FIND_FIRST_EX_LARGE_FETCH` (value 2) "Uses a larger buffer for directory queries, which can increase performance of the find operation" (Windows 7+). `FIND_FIRST_EX_ON_DISK_ENTRIES_ONLY` (4) limits to files physically on disk when a virtualization filter is present (useful to avoid hydrating cloud placeholders). Use `\\?\` prefix to exceed MAX_PATH. Results are unsorted. If the path is a symlink, data describes the link not the target. NTFS attribute info from find may be slightly stale on heavily loaded systems. — [Microsoft Learn: FindFirstFileExW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-findfirstfileexw)
- **Squarified treemap**: Bruls, Huizing, van Wijk, "Squarified Treemaps," Proc. Joint Eurographics/IEEE TCVG Symp. Visualization 2000, pp. 33–42. Standard slice-and-dice yields thin rectangles (aspect ratios 16 and 36 in the paper's example); squarified is greedy: sort items by size descending, add items to the current row while the worst aspect ratio in the row improves, otherwise fix the row and start a new one in the remaining rectangle. Paper PDF: https://www.win.tue.nl/~vanwijk/stm.pdf. — [WUSTL copy of the paper](https://classes.engineering.wustl.edu/cse557/readings/squarified-treemap.pdf); [arXiv 1609.00754 (extension)](https://arxiv.org/pdf/1609.00754)
- Rust `treemap` crate exists on crates.io implementing squarified layout (v0.3.2). — [docs.rs treemap](https://docs.rs/crate/treemap/latest)
- **Rust `trash` crate** v5.4.0: `trash::delete`, `trash::delete_all`, `TrashContext`, and an `os_limited` module (list/restore/purge functionality for Windows and Freedesktop); docs page does not state whether Windows uses IFileOperation or SHFileOperation. — [docs.rs trash](https://docs.rs/trash/latest/trash/)

### Inferences
**Scanner architecture**
- Mode A (elevated, NTFS): open `\\.\C:` and read `$MFT` (via `FSCTL_GET_NTFS_VOLUME_DATA` → MFT location, or enumerate with `FSCTL_ENUM_USN_DATA` which returns parent FRN + name for every record; sizes then need `$DATA` attribute parsing or per-file queries) — design is general NTFS knowledge (†), consistent with the WizTree description above. Build `FRN → (parent FRN, name, size, alloc size, timestamps, attributes)` arrays, then aggregate bottom-up. Also enables later USN-journal incremental rescans.
- Mode B (non-elevated / non-NTFS / folders): parallel directory walk (work-stealing pool, one task per directory) using `FindFirstFileExW(L"\\\\?\\dir\\*", FindExInfoBasic, ..., FIND_FIRST_EX_LARGE_FETCH)`; `FindExInfoBasic` skips 8.3 short names (Windows 7+, from general knowledge†). Alternative: `NtQueryDirectoryFile`/`GetFileInformationByHandleEx(FileIdExtdDirectoryInfo)` to also get file IDs for hardlink detection†.
- Always: do not follow reparse points (junctions/symlinks) to avoid double-counting and loops; count hardlinked files once (by volume serial + file ID); report both logical size and allocated size (compressed/sparse/OneDrive placeholders differ — WinDirStat surfaces logical vs physical); pass `FIND_FIRST_EX_ON_DISK_ENTRIES_ONLY` or check `FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS`/`OFFLINE` to never hydrate cloud files.
- Show "system/hidden" buckets that a non-admin scan cannot see (e.g., `System Volume Information`, `pagefile.sys`, `hiberfil.sys`) as "Unknown/inaccessible = volume used − scanned".

**Visualizations and lists**
- Treemap: squarified layout per directory level (recursive), with cushion shading optional; color by extension category; click to drill down; reuse the `treemap` crate or implement the ~100-line greedy algorithm.
- File-type breakdown: aggregate by lowercase extension → category map (Video, Images, Audio, Archives, Executables/Installers, Disk images `.iso/.vhdx`, Dev artifacts `node_modules/target/.git`, Documents, Other); show count + bytes + % of scanned.
- Largest files: bounded min-heap of top N (e.g., 1,000) during the scan — O(n log N), no full sort.
- Largest folders: computed from the aggregated tree.
- Old-file finder: filter by last-modified (and optionally last-access — note NTFS last-access updates are often disabled/lazy†) older than N days and larger than M MB, excluding system paths.
- Empty-folder finder: post-order traversal; a folder is empty if it has no files and all children are empty; exclude folders with special attributes (reparse points, `desktop.ini`-only folders treated as empty optionally), anything under `%SystemRoot%`, `%ProgramFiles%`, `%ProgramData%`, and app-package folders (UWP apps expect certain empty dirs).
- Developer junk finder (high value): locate `node_modules`, `target` (Cargo), `bin/obj` (.NET), `.gradle`, `__pycache__`, `.venv` under user project folders, with last-modified of the parent project.

**Duplicate finder**
- Pipeline: (1) candidates = regular files ≥ min size (e.g., 1 MB default), skip reparse points/cloud placeholders; (2) dedupe hardlinks by (volume serial, 128-bit file ID) — hardlinks are not duplicates; (3) group by exact size, drop singletons; (4) partial hash of first 4–64 KB (and optionally last 4–64 KB, cheap disambiguation for media files with identical headers); drop singletons; (5) full-content hash with a fast 128-bit+ hash — xxHash3-128 (non-cryptographic, fastest) or BLAKE3 (cryptographic, multithreaded, near-memcpy speed) — BLAKE3 preferred if results may be used to auto-delete; (6) optional byte-by-byte verify before deletion. WinDirStat's "sparse hashing" (sampled blocks) is a probable-match option. (Algorithm choice and hash recommendations are design inferences, not sourced this session.)
- Deletion UX: keep-one rules (oldest, newest, shortest path, in preferred folder); never offer to delete within `%SystemRoot%`, `%ProgramFiles%`, `WinSxS`, `DriverStore`; replace-with-hardlink option only same-volume NTFS.

**Safe deletion**
- Default all user-initiated deletes to the Recycle Bin via `trash::delete_all` (batch to get one undo operation); for cleaner categories (caches/temp), permanent deletion is acceptable but log every path and size.
- Recycle Bin caveats: items >Recycle Bin quota, on network shares or removable drives may be permanently deleted (general Windows behavior†) — detect and warn; IFileOperation with `FOFX_RECYCLEONDELETE`/`FOF_ALLOWUNDO` is the native API if the crate's behavior is insufficient (crate's Windows backend not confirmed from docs).
- Use `\\?\` long paths and handle read-only attribute clearing; skip files locked by running processes (report as "in use").

### Gaps
- Official WizTree FAQ and WinDirStat source/wiki were not fetched; whether WinDirStat 2.x literally parses the MFT vs uses another accelerated API is unconfirmed (site only says "accelerated local NTFS scans").
- `FindExInfoBasic` semantics (skips short names) not confirmed from the fetched page (only the flags table was retrieved).
- `trash` crate's Windows backend implementation (IFileOperation vs SHFileOperation) unconfirmed from docs; would need source inspection.
- No benchmark sources fetched for xxHash3 vs BLAKE3 throughput.
- MFT/USN API details (FSCTL_ENUM_USN_DATA etc.) not verified against Microsoft docs this session.

---

## Q6. Which categories give real space savings vs trivial

### Takeaway
Real savings come from a handful of categories: Windows.old/upgrade staging (often 10–30+ GB, from general knowledge), WinSxS/Windows Update Cleanup and Delivery Optimization (multi-GB per TechTarget), driver installer leftovers and old DriverStore packages, game launcher shader/depot caches, streaming caches (Spotify), developer package caches (npm/NuGet/cargo/Gradle/pip — commonly multi-GB), Live Kernel Reports / memory dumps, and the user's own large/duplicate/old files found by the disk analyzer. Logs, Prefetch, font cache, thumbnails, MRU lists, and WinGet logs are trivial (KB–low MB) and exist for privacy/repair value, not space.

### Cited Findings
- Windows Update Cleanup and Delivery Optimization Files "can reclaim several gigabytes on a machine that has been running for a while." — [TechTarget](https://www.techtarget.com/searchenterprisedesktop/tip/How-to-use-Disk-Cleanup-in-Windows-11)
- WinGet logs self-limit to 100 files (trivial). — [Microsoft Learn: WinGet troubleshooting](https://learn.microsoft.com/en-us/windows/package-manager/winget/troubleshooting)
- Prefetch self-limits to 1,024 files and cleaning it costs performance. — [Windows Latest](https://www.windowslatest.com/2026/10/26/microsoft-explains-why-deleting-prefetch-can-slow-down-windows-11-as-its-designed-to-speed-up-app-launches/)
- Event logs are capped by configured max size (`/ms`). — [Microsoft Learn: wevtutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/wevtutil)
- Users report tens of GB of `.msp` files in `C:\Windows\Installer` (e.g., "How to safely delete 30GB of MSP files"). — [Microsoft Tech Community](https://techcommunity.microsoft.com/discussions/windows10space/how-to-safely-delete-30gb-of-msp-files-in-windows-10/4486997)

### Inferences
Tiering for SysForge's UI (sizes are typical ranges from general experience, not sourced — present as "estimated" and always show measured size):
- **Tier 1 (GBs, high value)**: Previous Windows installation / `$WINDOWS.~BT`; Windows Update Cleanup (DISM); Delivery Optimization; `SoftwareDistribution\Download`; NVIDIA/AMD/Intel extracted installers; Live Kernel Reports + MEMORY.DMP; Steam shadercache/depotcache/httpcache; Spotify Storage; dev caches (npm, NuGet global packages, Gradle, cargo registry, pip, uv, Hugging Face `~\.cache\huggingface` model cache — very large for local-AI users); Windows Installer orphans (move-to-quarantine, expert); disk-analyzer findings (large/old/duplicate files, `node_modules`/`target` dirs, `.iso/.vhdx`).
- **Tier 2 (100 MB–1 GB)**: `%TEMP%`/`%SystemRoot%\Temp`; browser caches; Electron app caches (Teams/Discord/Slack/VS Code); D3DSCache & GPU shader caches; Office Wef; WER queues; Recycle Bin.
- **Tier 3 (trivial; privacy/repair only)**: CBS/DISM/WU/Panther logs, event logs, Defender logs, thumbnail cache, font cache (repair action), Explorer MRU/recent/shellbags, WinGet logs, Prefetch (never clean).
- Also surface "not junk but reclaimable via Windows settings": hibernation file (`powercfg /h off` or `/h /type reduced`†), Reserved Storage (`DISM /Online /Set-ReservedStorageState /State:Disabled`†), System Restore shadow storage (`vssadmin resize shadowstorage`†), CompactOS (`compact /compactos:always`†) — each with explicit warnings; all † unsourced this session.

### Gaps
- No authoritative, recent measurements found for typical sizes of each category on Windows 11 24H2+; all GB estimates beyond the TechTarget statement are unsourced.
- Hibernation/Reserved Storage/shadow storage/CompactOS commands were not verified against Microsoft docs this session.
