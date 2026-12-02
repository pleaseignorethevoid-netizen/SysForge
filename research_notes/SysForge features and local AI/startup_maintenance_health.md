# Startup Management, Built-in Maintenance Commands, and No-Admin System Health Data (Windows 11 24H2/25H2, Dec 2026)

> Method note: besides web sources, many claims were verified by running read-only commands on a real **Windows 11 Pro build 26300, non-elevated (IsAdmin = False), Windows PowerShell 5.1.26100** on 2026-12-02. These are cited as **[Local test]**. Items marked "(prior knowledge, not re-verified)" in Inferences come from general Windows knowledge and were not confirmed by a source this session. Treat them as needing a quick check before shipping.

## 1. Startup manager: autostart locations, startup impact, boot time, publisher verification

### Takeaway
Most autostart surfaces (Run keys, StartupApproved state, Startup folders, logon/boot scheduled tasks, services, Winlogon, AppInit, overlay handlers, browser profile files) can be **read without admin**. **Writing** is limited to HKCU entries, the user Startup folder and the user's own tasks. HKLM Run, services and most tasks need elevation. Task Manager's enable/disable is a flag under `...\Explorer\StartupApproved\*`, not a deletion from the Run key. The "Startup impact" thresholds are documented (High >1 s CPU or >3 MB disk). The boot-performance log (Diagnostics-Performance Event 100) is **not readable without admin**. The System log (Kernel-General 12, Kernel-Boot 27) and the `FwPOSTTime` registry value are readable and can serve as fallbacks.

### Cited Findings

**Run keys / StartupApproved (Task Manager enable/disable state)**
- Microsoft lists the Run keys `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` and `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` as startup-app locations, and warns about registry edits. — [Microsoft Support: Configure Startup applications](https://support.microsoft.com/hu-HU/Windows/Experience/startup-boot/configure-startup-applications-in-windows)
- Task Manager's enabled/disabled state lives under `HKLM|HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\(Run|Run32|StartupFolder ...)`, not in the Run key. Disabling writes a flag there and leaves the Run value in place. — [CodeProject forum](https://forum.codeproject.com/post/3613487); [TweakTown](https://www.tweaktown.com/guides/11602/i-stopped-trusting-the-startup-apps-tab-after-i-opened-this-utility-on-my-pc/images/applenews.png)
- Byte encoding (community-observed, not documented by Microsoft): first byte `02` = enabled and `03` = disabled. The value is 12 bytes, and the remaining bytes appear to hold a FILETIME of when the item was disabled. — [CodeProject forum](https://forum.codeproject.com/post/3613487)
- [Local test] `HKCU\...\Explorer\StartupApproved` has subkeys `Run` and `StartupFolder`. Values seen: `OneDriveSetup : {1,0,0,0...}` and `RazerAppEngine : {2,0,0,0...}`. So `01` also appears in practice, and enabled is not always `02`. **Treat an odd first byte or `02`/`06` as enabled and `03`/`07` as disabled. Safest rule: "bit 0 set and byte != 0x02 → check", i.e. verify against Task Manager.**

**Scheduled tasks at logon/boot**
- [Local test] Without admin, `Get-ScheduledTask | Where-Object { $_.Triggers | Where-Object { $_.CimClass.CimClassName -in 'MSFT_TaskLogonTrigger','MSFT_TaskBootTrigger' } }` returned **40 tasks**. Logon and boot tasks can be enumerated without elevation, though tasks with restrictive ACLs may be hidden.
- [Local test] The `schtasks /query /fo csv /v` header columns, verbatim: `"HostName","TaskName","Next Run Time","Status","Logon Mode","Last Run Time","Last Result","Author","Task To Run","Start In","Comment","Scheduled Task State","Idle Time","Power Management","Run As User","Delete Task If Not Rescheduled","Stop Task If Runs X Hours and X Mins","Schedule","Schedule Type","Start Time","Start Date","End Date","Days","Months","Repeat: Every","Repeat: Until: Time","Repeat: Until: Duration","Repeat: Stop If Still Running"`. Note that the column headers are **localized**. Prefer `Get-ScheduledTask` (or the Task Scheduler COM API `Schedule.Service`) over parsing schtasks text. A task with multiple triggers produces multiple CSV rows.

**Services (start types)**
- [Local test] `Get-CimInstance Win32_Service` exposes `StartMode` (Auto/Manual/Disabled) plus a separate boolean **`DelayedAutoStart`**. Example: BITS = Auto + DelayedAutoStart True, WSearch = Auto + True, wuauserv = Auto + False. `sc.exe qc BITS` prints `START_TYPE : 2 AUTO_START (DELAYED)`. The registry equivalent is `HKLM\SYSTEM\CurrentControlSet\Services\<name>\Start` (2 = auto, 3 = manual, 4 = disabled) plus `DelayedAutostart` = 1.

**Explorer shell icon overlays (15-slot limit)**
- The limit of 15 comes from `ImageList_SetOverlayImage`, which supports at most 15 overlays per image list. — [Old New Thing (Raymond Chen)](https://devblogs.microsoft.com/oldnewthing/20190313-00/?p=101094)
- Microsoft says 15 slots exist and 4 are reserved by the system. Explorer uses the first entries in `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\ShellIconOverlayIdentifiers`, enumerated in ASCII/alphabetical order, which is why vendors prefix key names with spaces. — [Microsoft KB 3106961](https://support.microsoft.com/en-us/kb/3106961); [MS archive blog (TFS Power Tools)](https://learn.microsoft.com/ja-jp/archive/blogs/youhana/why-am-i-not-seeing-the-icon-overlays-in-shell-extensions-tfs-power-tools)
- Sources disagree on usable third-party slots: Ivanti says 12 and ghacks says 11. OneDrive registers about 7 overlays with leading spaces, which pushes Dropbox and TortoiseGit out of the visible set. — [Ivanti](https://www.ivanti.com/blog/obsessing-over-the-details-so-your-users-dont-have-to); [ghacks](https://www.ghacks.net/2016/07/24/fix-sync-icons-not-showing-explorer/); [Impress Watch](https://forest.watch.impress.co.jp/docs/serial/yajiuma/2089518.html)
- [Local test] Non-admin read of the overlay key count returned 9 entries.

**Winlogon / AppInit_DLLs (read-only security checks)**
- [Local test] Non-admin read of `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` returned `Shell = explorer.exe` and `Userinit = C:\Windows\system32\userinit.exe,` (the trailing comma is normal). Any other value should be flagged.
- [Local test] `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows` returned `AppInit_DLLs` empty and `LoadAppInit_DLLs = 0`. Flag a non-empty `AppInit_DLLs` combined with `LoadAppInit_DLLs = 1`.

**Browser extensions (listing only)**
- [Local test] Edge profile files exist at `%LOCALAPPDATA%\Microsoft\Edge\User Data\Default\Preferences` and `...\Secure Preferences`. The Chrome equivalent is `%LOCALAPPDATA%\Google\Chrome\User Data\<Profile>\` (Chrome was not installed on the test machine). Firefox profiles are under `%APPDATA%\Mozilla\Firefox\Profiles\<profile>\` (the folder exists). Each profile contains `extensions.json`, per Firefox convention.

**Startup impact (Task Manager)**
- Thresholds: **High** = >1 s CPU **or** >3 MB disk I/O at startup. **Medium** = 300 ms–1 s CPU or 300 KB–3 MB disk. **Low** = <300 ms CPU **and** <300 KB disk. **"Not measured"** = the app did not run at the measured startup. — [WinHelpOnline](https://www.winhelponline.com/blog/task-manager-startup-impact-calculated-bootckcl/); [Winaero](https://winaero.com/how-the-windows-8-task-manager-calculates-startup-impact-of-apps); originally from the [Microsoft AskPerf blog on the Win8 Task Manager](https://techcommunity.microsoft.com/blog/askperf/windows-8--windows-server-2012-the-new-task-manager/375149)
- WinHelpOnline's URL slug ("bootckcl") indicates that the data comes from the boot trace `%SystemRoot%\Prefetch\ReadyBoot\` / `bootckcl.etl`. — [WinHelpOnline](https://www.winhelponline.com/blog/task-manager-startup-impact-calculated-bootckcl/)
- One secondary blog (ONES) gives conflicting thresholds (High >300 ms). It is unverified, so use the Microsoft-derived numbers. — [ONES](https://ones.com/blog/?p=1069696)

**Last boot duration**
- Event ID 100 in `Microsoft-Windows-Diagnostics-Performance/Operational` ("Windows has started up") contains `BootTime`, `MainPathBootTime`, `BootPostBootTime`, `BootKernelInitTime`, `BootDriverInitTime`, `BootDevicesInitTime` and more. BootTime = MainPathBootTime + BootPostBootTime. Query: `wevtutil qe Microsoft-Windows-Diagnostics-Performance/Operational /rd:true /f:xml /q:"*[System[(EventID = 100)]]"` or `Get-WinEvent -FilterHashtable @{LogName='Microsoft-Windows-Diagnostics-Performance/Operational';Id=100}`. — [TechNet wiki: Event ID 100](https://learn.microsoft.com/en-us/archive/technet-wiki/11559.event-id-100-windows-diagnostics-performance); [GitHub gist](https://gist.github.com/sub314xxl/59af788fe636ba026dfeba7aaf1ca11a); [Event Log Explorer blog](https://eventlogxp.com/blog/windows-boot-performance-diagnostics-1/?amp=1)
- Event 100 is not always logged. — [Microsoft KB 2966921](https://support.microsoft.com/en-us/kb/2966921)
- **[Local test] Non-admin `Get-WinEvent` on Diagnostics-Performance/Operational fails with "Attempted to perform an unauthorized operation." This source needs admin.**
- [Local test] **No-admin alternatives that work:**
  - System log, `Microsoft-Windows-Kernel-General` Event **12** (OS start time).
  - `Microsoft-Windows-Kernel-Boot` Event **27** ("The boot type was 0x0"; 0x0 = cold boot, 0x1 = hybrid/fast startup).
  - `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power\FwPOSTTime` = **7584** (ms), which is Task Manager's "Last BIOS time".
  - `Win32_OperatingSystem.LastBootUpTime`.

**Publisher / signature column**
- [Local test] `Get-AuthenticodeSignature "$env:windir\explorer.exe"` returned `Status = Valid, SignatureType = Catalog, IsOSBinary = True`, and `.SignerCertificate.Subject` = `CN=Microsoft Windows, O=Microsoft Corporation, L=Redmond, S=Washington, C=US`. Parse `CN=` from the subject for a "Publisher" column. Note that `SignatureType = Catalog` means the file is catalog-signed: no embedded signature, but valid through a catalog. Tools that only check embedded signatures will mislabel OS binaries as unsigned.

### Inferences
- Full set of locations to scan (prior knowledge, not re-verified):
  - `HKCU|HKLM\...\Run`, `RunOnce`, and `HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run|RunOnce`.
  - `HKCU|HKLM\...\Policies\Explorer\Run`.
  - Startup folders: `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup` (per user) and `%ProgramData%\Microsoft\Windows\Start Menu\Programs\StartUp` (all users).
  - `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\<exe>\Debugger`. Flag any Debugger value. Also check `SilentProcessExit\<exe>\MonitorProcess`.
  - `HKLM|HKCU\Software\Classes\*\shellex\ContextMenuHandlers`, `Directory\shellex\ContextMenuHandlers`, and `Folder\shellex\ContextMenuHandlers`.
  - Packaged (MSIX/Store) startup tasks. They appear in Task Manager but are controlled via `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\<PackageFamily>\<TaskId>\State` (2 = enabled, 1 = disabled by user).
- To toggle Run items, mirror Task Manager: write the StartupApproved flag (reversible) rather than deleting Run values. This keeps SysForge's state consistent with Task Manager and Settings > Apps > Startup.
- Scheduled tasks: `Disable-ScheduledTask -TaskPath '\' -TaskName 'X'` / `Enable-ScheduledTask` (or `schtasks /Change /TN "X" /DISABLE`). A non-admin user can do this for tasks they own. Tasks under `\Microsoft\` and SYSTEM tasks need elevation.
- Services: change start type with `sc.exe config <svc> start= auto|delayed-auto|demand|disabled` (the space after `=` is required) or `Set-Service -StartupType`. Windows PowerShell 5.1's `Set-Service` lacks AutomaticDelayedStart; PowerShell 7 has it. Requires admin. Recommend only Manual for third-party services, never Disabled for Microsoft services. Common third-party bloat services (prior knowledge): Adobe ARM/AdobeUpdateService, Google Update (gupdate/gupdatem), Edge Update (edgeupdate/edgeupdatem), Steam Client Service, Razer/Logitech/Corsair/ASUS Armoury Crate helpers, Dropbox Update, Apple Mobile Device Service / Bonjour, OEM telemetry (e.g. Dell SupportAssist, HP Analytics).
- Browser extension lists: in Chromium `Preferences` / `Secure Preferences` JSON, read `extensions.settings.<id>` → `manifest.name`, `state`, `location`. The per-extension folder is `<Profile>\Extensions\<id>\<version>\manifest.json`. In Firefox `extensions.json`, read `addons[]` → `id`, `defaultLocale.name`, `active`, `type`. Read only; Chromium MACs `Secure Preferences`, so do not edit it.

### Gaps
- No official Microsoft documentation for the StartupApproved byte format. The local observation of `01` as a first byte means the "02/03" rule is incomplete.
- Could not find a documented, non-admin API exposing Task Manager's per-app startup-impact numbers. The data appears to come from boot tracing (bootckcl.etl), which needs admin to read. SysForge would have to approximate it (e.g., process CPU time shortly after logon).
- Autoruns' own location list was not fetched this session.

## 2. Maintenance commands: syntax, admin, output, risks

### Takeaway
Nearly all repair and cleanup commands need elevation. In a non-admin test, `powercfg /energy`, `/sleepstudy` and `winmgmt /verifyrepository` all refused. `powercfg /batteryreport`, `compact /compactos:query`, `pnputil /enum-drivers` (now with `/format csv|xml`), `winget upgrade --all` and Defender status work without admin. `DISM ... /ResetBase` is irreversible. The official Windows Update reset procedure renames `DataStore`, `Download` and `catroot2` rather than deleting them. WMIC is now fully removed, so use PowerShell/CIM.

### Cited Findings

**Windows Update reset (Microsoft's official manual procedure, elevated)**
- Simple reset: `net stop wuauserv` → `rd /s /q %systemroot%\SoftwareDistribution` → `net start wuauserv`. — [Microsoft Learn: Additional resources for Windows Update](https://learn.microsoft.com/en-us/troubleshoot/windows-client/installing-updates-features-roles/additional-resources-for-windows-update)
- Full procedure:
  1. `net stop bits`, `net stop wuauserv`, `net stop cryptsvc`.
  2. `Del "%ALLUSERSPROFILE%\Application Data\Microsoft\Network\Downloader\qmgr*.dat"`.
  3. Only if needed: `Ren %Systemroot%\SoftwareDistribution\DataStore DataStore.bak`, `Ren %Systemroot%\SoftwareDistribution\Download Download.bak`, `Ren %Systemroot%\System32\catroot2 catroot2.bak`.
  4. Optional, **not recommended**: `sc.exe sdset bits ...` / `sc.exe sdset wuauserv ...` overwrite the services' ACLs with defaults.
  5. Re-register a list of DLLs with regsvr32 (atl, urlmon, mshtml, wuapi, wuaueng, qmgr, etc.).
  6. `netsh winsock reset`.
  7. `net start bits`, `net start wuauserv`, `net start cryptsvc`.

  Microsoft's article does **not** mention msiserver. Many community scripts also stop/start `msiserver`, which is harmless. — [Microsoft Learn](https://learn.microsoft.com/en-us/troubleshoot/windows-client/installing-updates-features-roles/additional-resources-for-windows-update)

**WMI repository**
- Syntax: `winmgmt /verifyrepository [path]`, `/salvagerepository` (consistency check, then rebuild with merge), `/resetrepository` (reset to install-time state). An inconsistency returns `ERROR_INTERNAL_DB_CORRUPTION` (1358). Microsoft says: "do not delete the WMI repository as a first action." The tool is in `%windir%\System32\wbem`. — [Microsoft Learn: winmgmt](https://learn.microsoft.com/en-us/windows/win32/wmisdk/winmgmt)
- [Local test] Non-admin `winmgmt /verifyrepository` printed `WMI repository verification failed / Error code: 0x80041003 / Facility: WMI / Description: Access denied`. **Requires admin.** A consistent repository prints "WMI repository is consistent" (prior knowledge).

**powercfg reports**
- `/batteryreport [/output file] [/xml] [/duration days]`: writes HTML to the **current directory** by default. — [Microsoft Learn: powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)
- `/energy [/output file] [/xml] [/duration seconds]`: default 60 s; run while idle; output in the current path. — [Microsoft Learn: powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)
- `/sleepstudy [/output] [/xml] [/duration days]`: Modern Standby report, last 3 days by default. `/systempowerreport` (`/spr`) and `/systemsleepdiagnostics` are documented as requiring admin. — [Microsoft Learn: powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)
- [Local test] Non-admin: `/batteryreport /output <path>` **succeeded** ("Battery life report saved to file path ..."). `/sleepstudy` and `/energy` both printed "This command requires administrator privileges and must be executed from an elevated command prompt."
- Hibernation: `powercfg /hibernate off|on`, `/hibernate /size <percent>` (min 50), and `/hibernate /type reduced|full`. Reduced supports Fast Startup (hiberboot) only. To switch to reduced, first run `powercfg /hibernate /size 0` and then `powercfg /hibernate /type reduced`. `HiberFileSizePercent` >= 40 counts as full. — [Microsoft Learn: powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)

**DISM / component store (elevated)**
- `Dism.exe /online /Cleanup-Image /StartComponentCleanup` deletes superseded components immediately, with no 30-day grace period. — [Microsoft Learn: Clean up the WinSxS folder](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- `... /StartComponentCleanup /ResetBase`: **IRREVERSIBLE.** "All existing update packages can't be uninstalled after this command is completed." — [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)
- Gentler option: `schtasks.exe /Run /TN "\Microsoft\Windows\Servicing\StartComponentCleanup"` (30-day grace, 1-hour timeout). Microsoft warns never to delete WinSxS manually. — [Microsoft Learn](https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/clean-up-the-winsxs-folder)

**pnputil driver store**
- [Local test] Live `pnputil /?` help on build 26300:
  - `/enum-drivers [/class <name|GUID>] [/files] [/ids] [/devices] [/format <txt|xml|csv>] [/output-file [<filename>]]`
  - `/delete-driver <oem#.inf> [/uninstall] [/force] [/reboot]`. `/force` deletes even if in use, so **never use it in a cleaner**.
  - `/format` also exists on `/enum-devices` and `/enum-classes`.
- [Local test] Non-admin `pnputil /enum-drivers` works. Text record fields: `Published Name: oem31.inf`, `Original Name`, `Provider Name`, `Class Name`, `Class GUID`, `Driver Version: 08/03/2026 1.0.4263.0` (date then version), `Signer Name`, `Attributes: Universal`, `WHCP Version`. To find old duplicates, group by `Original Name` + `Provider` + `Class`, keep the highest version, and treat the rest as candidates. Use `/format csv` rather than parsing localized text.

**CompactOS**
- [Local test] Non-admin `compact /compactos:query` works. Output: "The system is not in the Compact state because Windows has determined that, it is not beneficial for this system." `compact /compactos:always|never` needs admin (prior knowledge).

**WMIC (deprecated → removed)**
- WMIC has been **removed** from supported Windows 11 versions and is **no longer available as a Feature on Demand**. The removal shipped in the August 2026 preview update for 24H2/25H2 and the September 2026 preview for 26H1. WMI itself is unaffected; use PowerShell/CIM. — [Microsoft Support KB 5067470](https://support.microsoft.com/help/5067470); [MC1462813](https://mc.merill.net/message/MC1462813); [PCWorld](https://www.pcworld.com/article/3214856/microsoft-is-killing-this-25-year-old-windows-tool-your-scripts-might-break.html)
- Pureinfotech dates it to the September 2026 security update, which conflicts with MS Message Center's August preview. — [Pureinfotech](https://pureinfotech.com/windows-11-removes-wmic-command-line-tool/)
- [Local test] `Get-Command wmic` → not found on build 26300.

**winget**
- [Local test] `winget upgrade --help` lists these switches:
  - `-r,--recurse,--all`: "Upgrade all installed packages to latest if available".
  - `-u,--unknown,--include-unknown`
  - `-h,--silent`
  - `--accept-package-agreements`, `--accept-source-agreements`
  - `--scope user|machine`, `--uninstall-previous`, `--allow-reboot`

  Suggested invocation: `winget upgrade --all --silent --accept-package-agreements --accept-source-agreements`. List-only mode: plain `winget upgrade`.

**Defender**
- [Local test] `MpCmdRun.exe -?` (at `%ProgramFiles%\Windows Defender\MpCmdRun.exe`) shows `-Scan [-ScanType #] [-File <path> ...]` and `-SignatureUpdate [-UNC | -MMPC]`. ScanType 1 = quick, 2 = full (prior knowledge). The PowerShell equivalents are `Start-MpScan -ScanType QuickScan` and `Update-MpSignature` (prior knowledge). The current platform binary also lives under `%ProgramData%\Microsoft\Windows Defender\Platform\<ver>\MpCmdRun.exe`.

**Pagefile**
- [Local test] Non-admin `Get-CimInstance Win32_PageFileUsage` returned `Name C:\pagefile.sys, AllocatedBaseSize 90112, CurrentUsage 364, PeakUsage 388` (MB). `Win32_ComputerSystem.AutomaticManagedPagefile = True`.

### Inferences
Prior knowledge, not re-verified this session. All need admin unless noted.

**Search index**
- Rebuilding requires stopping `WSearch`, deleting `%ProgramData%\Microsoft\Search\Data\Applications\Windows\Windows.edb` (or `Windows.db` on 24H2+, which uses SQLite-backed `Windows.db` files), and restarting. Alternatively, set `HKLM\SOFTWARE\Microsoft\Windows Search\SetupCompletedSuccessfully = 0` and restart the service.
- Safer UI route: `control srchadmin.dll` → Advanced → Rebuild. Re-indexing can take hours.

**Microsoft Store**
- `wsreset.exe` clears the Store cache. `wsreset.exe -i` re-installs the Store if it is missing; it runs in the background and a notification appears when done.

**Print spooler**
- `net stop spooler` → `del /q /f %SystemRoot%\System32\spool\PRINTERS\*.*` → `net start spooler`. This deletes all pending print jobs.

**Memory diagnostic**
- `mdsched.exe` opens a dialog offering to restart now or on next boot. Results appear after reboot in the System log, source `MemoryDiagnostics-Results`, Event 1201/1101. No CLI-only result output.

**SSD/disk health**
- `Get-PhysicalDisk` (HealthStatus, OperationalStatus, MediaType, BusType) **works non-admin** [Local test].
- `Get-StorageReliabilityCounter` **fails non-admin** with "Access to a CIM resource was not available to the client" [Local test]. Its class `MSFT_StorageReliabilityCounter` has these properties [Local test]: `DeviceId, FlushLatencyMax, LoadUnloadCycleCount, LoadUnloadCycleCountMax, ManufactureDate, PowerOnHours, ReadErrorsCorrected, ReadErrorsTotal, ReadErrorsUncorrected, ReadLatencyMax, StartStopCycleCount, StartStopCycleCountMax, Temperature, TemperatureMax, Wear, WriteErrorsCorrected, WriteErrorsTotal, WriteErrorsUncorrected, WriteLatencyMax`.
- `Wear` is percentage used (NVMe). Many values are 0/null on USB or some controllers.

**Network reset** (requires reboot for the IP/winsock resets)
- `netsh int ip reset`, `netsh winsock reset`, `ipconfig /flushdns` (non-admin OK).
- `ipconfig /release` then `ipconfig /renew` (non-admin generally OK; drops connectivity).
- `arp -d *` (admin), `nbtstat -R` (admin).
- Settings > Network > Advanced > Network reset removes and reinstalls all adapters and VPN clients. It is more destructive.

**Group Policy**
- `gpupdate /force` runs without admin for user policy; computer policy refresh needs elevation in practice.

**Component store analysis**
- `Dism /Online /Cleanup-Image /AnalyzeComponentStore` (admin, several minutes). Prints "Windows Explorer Reported Size of Component Store", "Actual Size of Component Store", "Shared with Windows", "Backups and Disabled Features", "Cache and Temporary Data", "Date of Last Cleanup", "Number of Reclaimable Packages", and "Component Store Cleanup Recommended : Yes/No". Parse the last line to decide.

**Disk cleanup**
- `cleanmgr /sageset:N` (UI to choose categories, stored under `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches\<handler>\StateFlags000N`), then `cleanmgr /sagerun:N`.
- Cleanmgr is deprecated in favor of Settings > Storage but still ships.
- Storage Sense has no documented CLI trigger. Open `ms-settings:storagesense`. Policy/config lives under `HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy` (value `01` = on).

**Disk check**
- `chkdsk C: /scan` (admin): online scan without dismount. `/spotfix` may require a reboot.

**Defender scans**
- Quick scans take about 1–5 minutes and full scans can take hours. `Start-MpScan` / `Update-MpSignature` typically require admin.

**hiberfil.sys savings**
- `powercfg /h off` deletes hiberfil.sys (often 40% of RAM by default when full) and also disables Fast Startup.

### Gaps
- Not verified with a source this session: wsreset `-i` behavior, mdsched result event IDs, Search index rebuild file names on 24H2, Storage Sense trigger method, `chkdsk /scan` timing, the netsh/arp/nbtstat admin matrix, and `Start-MpScan` admin requirements. These are listed as prior knowledge above.
- Did not test elevated commands (cannot elevate in this session), so exact success output strings for DISM/winmgmt/chkdsk are not captured.
- Typical durations are not documented by Microsoft except powercfg `/energy` (60 s default) and the StartComponentCleanup task's 1-hour timeout.

## 3. System health dashboard without admin (plus Rust `sysinfo`)

### Takeaway
Without admin, the following work:
- OS/build, uptime/boot time, GPU, disk HealthStatus (`Get-PhysicalDisk`), pagefile, pending-reboot registry checks.
- Defender status (`Get-MpComputerStatus`), activation (`SoftwareLicensingProduct`), hotfix dates, the WU COM history, and `BatteryFullChargedCapacity`.

These do **not** work without admin:
- Diagnostics-Performance log, `Get-StorageReliabilityCounter`, and `MSAcpi_ThermalZoneTemperature` (access denied).
- `BatteryStaticData` ("Generic failure").
- `Win32_Battery.DesignCapacity`/`FullChargeCapacity`, which are empty.

For design-vs-full capacity without admin, use `powercfg /batteryreport /xml` or the IOCTL_BATTERY API. `sysinfo` is at **0.40.5** (released 2026-11-30, MSRV 1.95).

### Cited Findings
- [Local test] `Win32_OperatingSystem` → `Caption "Microsoft Windows 11 Pro"`, `Version 10.0.26300`, `BuildNumber 26300`, `LastBootUpTime`.
- [Local test] `Win32_VideoController` → `Name "Intel(R) Arc(TM) Graphics"`, `DriverVersion 32.0.101.9175`, `AdapterRAM 4293918720`. **AdapterRAM is a uint32 and caps at about 4 GB**, so use DXGI (`IDXGIAdapter::GetDesc` → `DedicatedVideoMemory`) for accurate VRAM.
- [Local test] `Get-PhysicalDisk` non-admin → `FriendlyName, MediaType (SSD/Unspecified), HealthStatus (Healthy), OperationalStatus (OK), BusType (NVMe/USB)`.
- [Local test] `Get-StorageReliabilityCounter` non-admin → "Access to a CIM resource was not available to the client." (**admin required**).
- [Local test] `Get-CimInstance -Namespace root\wmi -ClassName MSAcpi_ThermalZoneTemperature` non-admin → "Access denied".
- [Local test] `root\wmi BatteryStaticData` non-admin → "Generic failure". `root\wmi BatteryFullChargedCapacity` non-admin → `FullChargedCapacity = 66909` (mWh). `Win32_Battery` → `EstimatedChargeRemaining 95`, `BatteryStatus 2` (AC), and `DesignCapacity`/`FullChargeCapacity` **empty**.
- [Local test] `powercfg /batteryreport` works non-admin. `/xml` output contains DesignCapacity and FullChargeCapacity, so it is the no-admin route to battery wear. — syntax per [Microsoft Learn: powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)
- [Local test] `Get-MpComputerStatus` non-admin works. It returns `AMServiceEnabled, AntivirusEnabled, RealTimeProtectionEnabled, AntivirusSignatureLastUpdated, QuickScanEndTime, AMRunningMode = Normal`. AMRunningMode is "Passive Mode"/"EDR Block Mode" when a third-party AV is primary.
- [Local test] Activation: `Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f' AND PartialProductKey IS NOT NULL"` → `Name "Windows(R), Professional edition"`, `LicenseStatus 1`. LicenseStatus values: 0 Unlicensed, 1 Licensed, 2 OOBGrace, 3 OOTGrace, 4 NonGenuineGrace, 5 Notification, 6 ExtendedGrace (value meanings from prior knowledge). This query is slow, several seconds, so run it async.
- [Local test] Pending-reboot checks work non-admin:
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired` (key exists = reboot needed).
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending`.
  - `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\PendingFileRenameOperations` (REG_MULTI_SZ). It had 22 entries on the test box while the other two were absent, which shows PFRO is often non-empty from app installers/updaters and is a **noisy** signal. Weight it lower or filter it.
- [Local test] Last update install:
  - `Win32_QuickFixEngineering` sorted by `InstalledOn` → `KB5132061 11/27/2026`. Date only, no time.
  - The WU COM API `Microsoft.Update.Session` → `CreateUpdateSearcher().QueryHistory(0,n)` returns `Date, Title, ResultCode`. It works non-admin, but only 1 history entry was returned (a Defender intelligence update), so the history may be sparse.
- [Local test] Pagefile: `Win32_PageFileUsage` (see section 2).
- **sysinfo crate:** latest **0.40.5** (2026-11-30). Earlier versions: 0.40.4 (2026-11-16), 0.40.3 and 0.40.2 (2026-11-11), 0.40.1 (2026-10-30). All declare `rust_version = 1.95`. — [crates.io API](https://crates.io/api/v1/crates/sysinfo)
- sysinfo API per docs.rs (0.40.5):
  - Keep one `System` and refresh it. Use `refresh_cpu_usage()` and sleep `sysinfo::MINIMUM_CPU_UPDATE_INTERVAL` between refreshes before reading `cpus()`.
  - Memory: `total_memory()`, `used_memory()`, `total_swap()`, `used_swap()` (bytes).
  - Processes: `processes()` yields `(pid, process)` with `name()` and `disk_usage()`.
  - `Disks::new_with_refreshed_list()`, `Networks::new_with_refreshed_list()`, `Components::new_with_refreshed_list()`.
  - Static info: `System::name()`, `kernel_version()`, `os_version()`, `host_name()`.
  - Prefer `refresh_specifics(...)` for performance. Optional features: `multithread`, `serde`. — [docs.rs sysinfo](https://docs.rs/sysinfo/latest/sysinfo/)
- **API change to watch:** the 0.40 docs examples show constructors and some statics returning `Result`. `Components::new() -> Result<Self, Error>`, `new_with_refreshed_list() -> Result<Self, Error>`, `refresh(&mut self, remove_not_listed_components: bool)`. Examples use `if let Ok(mut sys) = System::new_all()` and match `System::boot_time()` / `System::uptime()` as `Ok/Err`. Older (0.3x) code that calls these without handling `Result` will not compile. — [docs.rs Components](https://docs.rs/sysinfo/latest/sysinfo/struct.Components.html); [docs.rs sysinfo](https://docs.rs/sysinfo/latest/sysinfo/)
- docs.rs did not state any Windows-specific requirement for Components/temperatures. — [docs.rs Components](https://docs.rs/sysinfo/latest/sysinfo/struct.Components.html)

### Inferences
- Native Win32 (no admin, via the `windows` crate):
  - CPU load: `GetSystemTimes` deltas, or PDH `\Processor Information(_Total)\% Processor Utility` (matches Task Manager on 24H2 better than `% Processor Time`).
  - RAM: `GlobalMemoryStatusEx` (`ullTotalPhys`, `ullAvailPhys`, `dwMemoryLoad`). Uptime: `GetTickCount64`.
  - CPU name: `HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0\ProcessorNameString`.
  - Disk free: `GetDiskFreeSpaceExW`. OS build/UBR: `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` (`CurrentBuild`, `UBR`, `DisplayVersion`). Do not trust `GetVersionEx`, which is manifest-dependent.
  - (prior knowledge)
- CPU temperature without admin: no reliable built-in source. MSAcpi_ThermalZoneTemperature is denied for non-admin users [Local test] and reports ACPI zone (not core) temperature even when it works. Since the test machine denies it, assume sysinfo `Components` returns empty or limited data on Windows without elevation (not confirmed by docs). Options: (a) show "N/A (requires admin/driver)"; (b) a disk temperature via an elevated helper (`StorageReliabilityCounter.Temperature`); (c) integrate LibreHardwareMonitor (kernel driver, admin), which adds driver-signing and anti-cheat risk.
- Battery wear without admin: parse `powercfg /batteryreport /xml /output <tmp>` (`<DesignCapacity>`, `<FullChargeCapacity>`), or call `SetupDiGetClassDevs(GUID_DEVCLASS_BATTERY)` + `DeviceIoControl(IOCTL_BATTERY_QUERY_INFORMATION, BatteryInformation)` → `BATTERY_INFORMATION.DesignedCapacity` / `FullChargedCapacity` (prior knowledge; typically works for standard users).
- Top processes by memory: sysinfo `process.memory()` (bytes, working set on Windows), or `K32GetProcessMemoryInfo` (PrivateUsage vs WorkingSetSize). Some protected processes will deny access for non-admin users. Show "access denied" gracefully.
- Avoid shelling out to PowerShell for every metric (startup cost about 300–800 ms per call). Query WMI/CIM directly from Rust with the `wmi` crate (COM) for `Win32_VideoController`, `MSFT_PhysicalDisk` (namespace `root\Microsoft\Windows\Storage`), `MSFT_MpComputerStatus` (namespace `root\Microsoft\Windows\Defender`) and `SoftwareLicensingProduct`.

### Gaps
- Could not confirm from docs exactly what sysinfo's Windows `Components` backend uses or whether it needs admin. The `Component` method signatures (temperature `Option<f32>`, max, critical, label) were not visible in the fetched portion.
- Did not confirm the exact sysinfo 0.40 signatures for `System::new_all`, `uptime` and `boot_time`. The docs examples imply `Result` returns, but this should be checked in the source/CHANGELOG before coding.
- `BatteryStaticData` "Generic failure" may be machine-specific rather than a privilege issue. It was not tested elevated.
- Tests ran on Insider-style build 26300. Behavior on 24H2 (26100) and 25H2 (26200) is expected to match but was not directly tested.
