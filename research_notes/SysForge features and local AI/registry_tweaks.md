# Reversible Windows 11 (24H2/25H2) Registry Tweaks for SysForge Tweak Manager

Scope note: 40+ tweaks not in the existing SysForge set. Every row says whether it was **verified this session** against a fetched source (URL given) or is **UNVERIFIED (prior knowledge)**, meaning it is a widely published key but was not re-confirmed against a primary source during this research. The report writer should keep that distinction. "Default" = value on a clean install; "absent" means the value does not exist by default, so "restore" must DELETE the value (not write 0). Winutil models this as `OriginalValue = <RemoveEntry>` ([winutil tweaks.json](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json)).

Abbreviations: `Adv` = `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced`; `CDM` = ContentDeliveryManager. Apply-scope column: **E** = restart Explorer (or broadcast WM_SETTINGCHANGE), **S** = sign out, **R** = reboot, **A** = app restart, **L** = applies live.

---

## 1. AI features (Copilot, Recall, Click to Do, Paint/Notepad AI, AI actions, Bing)

### Takeaway
Microsoft documents real policy values for Recall, Click to Do, Paint AI and the Copilot key in the WindowsAI Policy CSP (WindowsCopilot.admx). The legacy `TurnOffWindowsCopilot` policy is **deprecated and does not affect the new Copilot app** on 24H2+, so it is effectively a placebo there. Several newer AI policies only work on Enterprise and Education, not Pro.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Editions / notes | Source |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Turn off saving Recall snapshots | HKLM (or HKCU) `SOFTWARE\Policies\Microsoft\Windows\WindowsAI` | `DisableAIDataAnalysis` (DWORD) | 1 | absent (=0) | Yes (HKLM) | R/S | Pro, Ent, Edu; 24H2 KB5055627 (26100.3915)+. **Risk: existing snapshots are deleted when enabled. Deleting the value is reversible, but the lost data is not.** | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| 2 | Disallow Recall component | HKLM `SOFTWARE\Policies\Microsoft\Windows\WindowsAI` | `AllowRecallEnablement` (DWORD) | 0 | absent (CSP default 1) | Yes | R | Pro+. With 0, "the bits for Recall will be removed from the device" and snapshots are deleted; needs a restart. **Only semi-reversible**: deleting the value lets Recall be re-added as an optional feature. | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| 3 | Disable Click to Do | HKLM or HKCU `SOFTWARE\Policies\Microsoft\Windows\WindowsAI` | `DisableClickToDo` (DWORD) | 1 | absent (=0) | Yes for HKLM | S/R | Pro+. The CSP applicability table still says "Windows Insider Preview", but Win11Debloat ships it as a policy for build 22621+. | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai); [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| 4 | Disable Paint Cocreator | HKLM `SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint` | `DisableCocreator` (DWORD) | 1 | absent | Yes | A (restart Paint) | Pro+; 22H2 26100.3360+ / 22621.4870+ | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai); [Windows Latest](https://windowslatest.com/2026/02/06/how-i-disabled-13-ai-features-in-windows-11-safely-no-third-party-apps-needed) |
| 5 | Disable Paint Generative Fill | same key | `DisableGenerativeFill` (DWORD) | 1 | absent | Yes | A | same | same |
| 6 | Disable Paint Image Creator | same key | `DisableImageCreator` (DWORD) | 1 | absent | Yes | A | same. Generative erase and Remove background **cannot** be disabled by policy (per Windows Latest). | same |
| 7 | Disable Notepad AI (Copilot/Rewrite) | HKLM `SOFTWARE\Policies\WindowsNotepad` | `DisableAIFeatures` (DWORD) | 1 | absent | Yes | A | Third-party source only (winutil); I could not confirm it in Microsoft docs. | [winutil tweaks.json](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| 8 | Remap Copilot key | HKCU `SOFTWARE\Policies\Microsoft\Windows\CopilotKey` | AUMID string (REG_SZ). The CSP gives the key but **no value name**; it is commonly reported as `SetCopilotHardwareKey` (UNVERIFIED). | AUMID of target app, e.g. `Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe!Microsoft.MicrosoftOfficeHub` | absent | Writing HKCU\Software\Policies needs elevation (see Inferences) | S | User scope, Pro+. Users can change the key in Settings. Settings > Personalization > Text input > Copilot key is the supported non-policy route. | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| 9 | Hide "AI components" Settings page | HKLM `SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer` | `SettingsPageVisibility` (REG_SZ) | `hide:aicomponents` | absent | Yes | A (Settings) | **Shared value**: other hide: entries may already exist. SysForge must merge and un-merge, never overwrite. | [winutil tweaks.json](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| 10 | Disable Settings agentic search | HKLM `SOFTWARE\Policies\Microsoft\Windows\WindowsAI` | `DisableSettingsAgent` (DWORD) | 1 | absent | Yes | R | **Ent/Edu only, not Pro**; Insider. Low priority. | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| 11 | Turn off Windows Copilot (legacy) | HKCU `Software\Policies\Microsoft\Windows\WindowsCopilot` | `TurnOffWindowsCopilot` (DWORD) | 1 | absent | Elevation for HKCU\Policies | S | **FLAG: deprecated / placebo on 24H2+.** The CSP says it "isn't for the new Copilot experience". It still blocks Copilot install on upgrades from images that had the old pane. | [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai) |
| 12 | Hide AI actions menu in Explorer | Reported as HKLM (or HKCU) `SOFTWARE\Policies\Microsoft\Windows\Explorer` | `HideAIActionsMenu` (DWORD) | 1 | absent | Yes | E | **LOW CONFIDENCE**: only third-party sources, and the path in search snippets was garbled. The supported route is Settings > Apps > Actions with every toggle off; from build 26220.7344 the menu hides itself when no actions are enabled. | [TechJunkie via search](https://www.techjunkie.com/how-to-remove-ai-actions-from-file-explorer-menu-in-windows-11/); [Winaero](https://winaero.com/windows-11-will-allow-removing-ai-actions-for-file-explorer); [BetaNews](https://betanews.com/2025/12/07/microsoft-will-let-you-remove-ai-action-from-the-windows-11-context-menu/) |
| 13 | Bing web results in Start search (user toggle) | HKCU `Software\Microsoft\Windows\CurrentVersion\Search` | `BingSearchEnabled` (DWORD) | 0 | absent / 1 | No | E | Weak on its own in 24H2. The existing `DisableSearchBoxSuggestions` policy is the stronger control; Windows Latest says it plus uninstalling Copilot removes Copilot from Search. | [winutil tweaks.json](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json); [Windows Latest](https://windowslatest.com/2026/02/06/how-i-disabled-13-ai-features-in-windows-11-safely-no-third-party-apps-needed) |

- `RemoveMicrosoftCopilotApp` (HKLM/HKCU, WindowsAI CSP) is **not a toggle**. It is a one-time conditional uninstall: it only runs when M365 Copilot is also installed, the user didn't install the app, and it hasn't been launched in 28 days. It is Ent/Edu only, although the description text mentions Pro. **Exclude it from a reversible tweak manager.** — [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai)
- Recall-tuning policies (deny app/URI lists, storage duration, storage space, export) are Enterprise/Education only. — [MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai)
- Winutil and Win11Debloat disable Copilot by **uninstalling the app package** rather than by registry, plus Recall via the optional feature and the WSAIFabricSvc service. — [winutil tweaks.json](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json); [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features)
- Recall can also be removed with `Disable-WindowsOptionalFeature -Online -FeatureName "Recall"` (not registry). — [Windows Latest](https://windowslatest.com/2026/02/06/how-i-disabled-13-ai-features-in-windows-11-safely-no-third-party-apps-needed)

### Inferences
- On 24H2/25H2, no registry value reliably "turns off Copilot". Copilot is a Store app, so SysForge should present "Remove Copilot app" as a package action, separate from registry tweaks, and label `TurnOffWindowsCopilot` as legacy.
- `DisableAIDataAnalysis` and `AllowRecallEnablement=0` delete user data. The UI should warn that the tweak is reversible but the deleted snapshots are not.

### Gaps
- Exact value name under `...\CopilotKey` is unverified; the CSP page omits it.
- `HideAIActionsMenu` path and Microsoft support for it are unconfirmed.
- Not verified whether Home edition honors the WindowsAI/Paint policy values. The CSP only lists Pro/Ent/Edu.

---

## 2. Privacy

### Takeaway
Most per-user privacy toggles map to simple HKCU DWORDs that winutil documents, with known original values. Start recommendations can be turned off per user with `Start_IrisRecommendations` (documented by Microsoft). The `HideRecommendedSection` policy only works officially on Education/SE, and winutil's workaround fakes an education environment, which should be flagged.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Impact / risk | Source |
|---|---|---|---|---|---|---|---|---|---|
| 14 | Feedback frequency = Never | HKCU `Software\Microsoft\Siuf\Rules` | `NumberOfSIUFInPeriod` (DWORD), and delete `PeriodInNanoSeconds` (QWORD) | 0 | absent | No | L | Stops "rate Windows" prompts. Harmless. | [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json) |
| 15 | Inking & typing personalization off (ink) | HKCU `Software\Microsoft\InputPersonalization` | `RestrictImplicitInkCollection` (DWORD) | 1 | absent | No | S | Handwriting recognition personalization stops learning. | winutil |
| 16 | Inking & typing personalization off (text) | same | `RestrictImplicitTextCollection` (DWORD) | 1 | absent | No | S | Text prediction is less personalized. | winutil |
| 17 | Don't harvest contacts for input | HKCU `Software\Microsoft\InputPersonalization\TrainedDataStore` | `HarvestContacts` (DWORD) | 0 | absent | No | S | | winutil |
| 18 | Personalization privacy policy not accepted | HKCU `Software\Microsoft\Personalization\Settings` | `AcceptedPrivacyPolicy` (DWORD) | 0 | absent | No | S | Pairs with 15–17. | winutil |
| 19 | "Improve inking & typing" telemetry off | HKCU `Software\Microsoft\Input\TIPC` | `Enabled` (DWORD) | 0 | absent | No | L | | winutil |
| 20 | Online speech recognition off | HKCU `Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy` | `HasAccepted` (DWORD) | 0 | absent | No | L | **Breaks cloud voice typing (Win+H) and some Voice Access/Copilot voice features.** | winutil |
| 21 | Location off (device-wide) | HKLM `SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location` | `Value` (REG_SZ) | `Deny` | `Allow` | Yes | L | **Optional.** Breaks auto time zone, Find My Device, Weather, and Maps. Winutil also sets `HKLM\...\Sensor\Overrides\{BFA794E4-F964-4FDB-90F6-51056BFE4B44}\SensorPermissionState=0` (orig 1) and `HKLM\SYSTEM\Maps\AutoUpdateEnabled=0` (orig 1). | winutil |
| 22 | App launch tracking off | HKCU `Adv` | `Start_TrackProgs` (DWORD) | 0 | absent (=on) | No | E | Removes "Most used" in Start and Search history of apps. | winutil |
| 23 | Start recommendations (tips, shortcuts, new apps) off | HKCU `Adv` | `Start_IrisRecommendations` (DWORD) | 0 | 1 | No | E | Microsoft-documented. Doesn't remove the whole Recommended area on all builds. | [MS Learn Win11 settings reference](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11); [ElevenForum](https://www.elevenforum.com/t/enable-or-disable-tips-shortcuts-new-apps-and-more-on-start-in-windows-11.14346) |
| 24 | Hide Recommended section (policy) | HKLM `SOFTWARE\Policies\Microsoft\Windows\Explorer` | `HideRecommendedSection` (DWORD) | 1 | absent | Yes | E/S | **FLAG:** officially honored only on Education/SE. Winutil also writes `HKLM\SOFTWARE\Microsoft\PolicyManager\current\device\Start\HideRecommendedSection=1` and **`HKLM\...\PolicyManager\current\device\Education\IsEducationEnvironment=1`**. Faking an education environment is a hack with unknown side effects; offer it as "advanced" only. | winutil |
| 25 | Activity feed off | HKLM `SOFTWARE\Policies\Microsoft\Windows\System` | `EnableActivityFeed` (DWORD) | 0 | absent | Yes | R | Complements the existing Publish/UploadUserActivities. Note: the winutil summary showed 1 for this value, which conflicts with its intent. Use 0 to disable. | winutil (value conflict noted) |
| 26 | Edge Startup Boost off | HKLM `SOFTWARE\Policies\Microsoft\Edge` (mandatory) | `StartupBoostEnabled` (DWORD) | 0 | absent (Edge decides) | Yes | A | Saves RAM and boot work; Edge's first launch is slower. CIS recommends Disabled. **Side effect: Edge shows "Managed by your organization".** | [MS Learn Edge policy](https://learn.microsoft.com/DeployEdge/microsoft-edge-browser-policies/startupboostenabled); [Tenable CIS](https://www.tenable.com/audits/items/CIS_Microsoft_Intune_for_Edge_v1.0.0_L1.audit:2843af088b9a300a6d6ec0781ba40988) |
| 27 | Edge background running off | same | `BackgroundModeEnabled` (DWORD) | 0 | absent | Yes | A | Stops Edge processes starting at sign-in and staying alive after close. | [MS Learn Edge policy](https://learn.microsoft.com/DeployEdge/microsoft-edge-browser-policies/backgroundmodeenabled) |
| 28 | Edge debloat bundle | HKLM `SOFTWARE\Policies\Microsoft\Edge` | DWORD 0: `PersonalizationReportingEnabled`, `ShowRecommendationsEnabled`, `UserFeedbackAllowed`, `EdgeShoppingAssistantEnabled`, `ShowMicrosoftRewards`, `DiagnosticData`, `EdgeCollectionsEnabled`; DWORD 1: `HideFirstRunExperience` | as listed | absent | Yes | A | Same "managed" banner. Each is an individual, reversible value. | winutil |

- Lock-screen "fun facts, tips, tricks" and Spotlight overlays live in the **ContentDeliveryManager** family, which is already in SysForge's set: `RotatingLockScreenOverlayEnabled=0` and `SubscribedContent-338387Enabled=0` under `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager`. — UNVERIFIED (prior knowledge). Win11Debloat has a dedicated `-DisableLockscreenTips` option — [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features)
- "Show recently added apps": the policy `HKLM\SOFTWARE\Policies\Microsoft\Windows\Explorer\HideRecentlyAddedApps=1` (DWORD). — UNVERIFIED (prior knowledge)
- Office telemetry (optional): `HKCU\Software\Policies\Microsoft\Office\16.0\Common\ClientTelemetry\SendTelemetry=3` (DWORD, 3 = Neither) and `DisableTelemetry=1`. — UNVERIFIED (prior knowledge). Microsoft 365 "optional connected experiences" policies live under `HKCU\Software\Policies\Microsoft\Office\16.0\Common\Privacy`. — UNVERIFIED

### Inferences
- Privacy toggles under HKCU (14–23) are low-risk, need no admin, and are ideal defaults for a "recommended" preset. Location (21) should be opt-in.
- Any Edge policy triggers the "managed by your organization" UI. SysForge should warn about this and remove the values (not set them to 1) on revert.

### Gaps
- Not verified: `HideRecentlyAddedApps`, the Office telemetry keys, and the lock-screen CDM value names.

---

## 3. Taskbar & Start

### Takeaway
Microsoft's own "Reference for Windows 11 settings" documents TaskbarAl, TaskbarGlomLevel, ShowTaskViewButton, TaskbarDa, Start_Layout and Start_IrisRecommendations. The page's table formatting puts the value name in the key path; in the live registry these are DWORDs directly under `Adv`, as the tools write them. The Chat and Copilot taskbar buttons are obsolete on 24H2+.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Notes | Source |
|---|---|---|---|---|---|---|---|---|---|
| 29 | Taskbar alignment left | HKCU `Adv` | `TaskbarAl` (DWORD) | 0 | 1 (center) | No | L/E | | [MS Learn settings ref](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11); winutil |
| 30 | Search box style | HKCU `Software\Microsoft\Windows\CurrentVersion\Search` | `SearchboxTaskbarMode` (DWORD) | 0 = hidden, 1 = icon, 2 = box, 3 = icon+label | Varies by install/region (often 2 or 3) | No | L/E | Record the original before changing; don't assume a default. | winutil; [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| 31 | Hide Task View button | HKCU `Adv` | `ShowTaskViewButton` (DWORD) | 0 | 1 | No | L/E | | MS Learn settings ref; winutil |
| 32 | Never combine taskbar buttons (main display) | HKCU `Adv` | `TaskbarGlomLevel` (DWORD) | 2 | 0 (Always) | No | E | 0 = Always, 1 = When full, 2 = Never. Secondary displays: `MMTaskbarGlomLevel`, same values. | MS Learn settings ref; Win11Debloat |
| 33 | Start layout "More pins" | HKCU `Adv` | `Start_Layout` (DWORD) | 1 | 0 | No | E | 0 = Default, 1 = More pins, 2 = More recommendations. **May be ignored by the redesigned Start menu** (scrolling single page) rolling out on 24H2/25H2. Win11Debloat has separate "All Apps view" options for build 26200+. | MS Learn settings ref; [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| 34 | Show all pins by default (new Start) | HKCU `Software\Microsoft\Windows\CurrentVersion\Start` | `ShowAllPinsList` (DWORD) | 1 | 0 | No | E | Newer Start builds only. | MS Learn settings ref |
| 35 | Seconds in system clock | HKCU `Adv` | `ShowSecondsInSystemClock` (DWORD) | 1 | 0 | No | E | Build 22621.1928+. In 24H2 also under Settings > Time & language > Date & time. Small extra CPU/power cost (prior knowledge). | [ElevenForum tutorial](https://www.elevenforum.com/t/turn-on-or-off-show-seconds-in-system-tray-clock-in-windows-11.10591/) |
| 36 | Hide Widgets button | HKCU `Adv` | `TaskbarDa` (DWORD) | 0 | 1 | No | E | Differs from the existing AllowNewsAndInterests policy. Per-user UI only. **Since 2024, writing TaskbarDa can return "access denied" (UCPD driver protection); writing it via reg.exe may be blocked.** (UCPD claim: UNVERIFIED, prior knowledge.) | MS Learn settings ref |
| 37 | Hide Chat (Teams) button | HKCU `Adv` | `TaskbarMn` (DWORD) | 0 | 1 | No | E | **FLAG: obsolete/placebo on 23H2+/24H2.** Win11Debloat limits `-HideChat` to build ≤ 22621. | [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| 38 | Hide Copilot taskbar button | HKCU `Adv` | `ShowCopilotButton` (DWORD) | 0 | 1 | No | E | **FLAG: obsolete on 24H2+**, where Copilot is a pinned app; unpin or uninstall instead. — UNVERIFIED (prior knowledge) | — |
| 39 | Disable "Show account-related notifications" in Start | HKCU `Adv` | `Start_AccountNotifications` (DWORD) | 0 | 1 | No | E | Removes Microsoft account/backup nags on the Start profile flyout. — UNVERIFIED (prior knowledge) | — |
| 40 | Last active click (taskbar) | HKCU `Adv` | `LastActiveClick` (DWORD) | 1 | absent | No | E | Clicking a grouped app button cycles to its last active window. — key UNVERIFIED; feature listed by Win11Debloat | [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |

### Inferences
- These are all HKCU and Explorer-scoped, so they are safe and fully reversible. SysForge should batch them and restart Explorer once.
- Ship #37 and #38 hidden or labeled "legacy (22H2/23H2 only)".

### Gaps
- Not verified: whether `Start_Layout` still has any effect on the redesigned Start menu in late-2026 25H2 builds.
- Not verified: UCPD protection of `TaskbarDa`.

---

## 4. File Explorer & appearance

### Takeaway
Explorer navigation-pane items (Home, Gallery) are hidden by setting `System.IsPinnedToNameSpaceTree=0` on per-user CLSID keys. Dark mode and snap are straightforward HKCU values. Several popular Explorer keys (`FullPath`, `ShowRecent`/`ShowFrequent`, `UseCompactMode`, thumbnail cache `Autorun`) are long-standing but were not re-verified this session.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Notes | Source |
|---|---|---|---|---|---|---|---|---|---|
| 41 | Remove Gallery from nav pane | HKCU `Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}` | `System.IsPinnedToNameSpaceTree` (DWORD) | 0 | absent | No | E | Revert: delete the value (and the key if SysForge created it). | winutil |
| 42 | Remove Home from nav pane | HKCU `Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}` | `System.IsPinnedToNameSpaceTree` (DWORD) | 0 | absent | No | E | **Depends on the existing LaunchTo tweak** (LaunchTo=1 This PC); otherwise Explorer opens to a hidden Home. | winutil |
| 43 | Dark mode (apps) | HKCU `Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` | `AppsUseLightTheme` (DWORD) | 0 | 1 | No | L (broadcast `ImmersiveColorSet`) | | winutil |
| 44 | Dark mode (system/taskbar) | same | `SystemUsesLightTheme` (DWORD) | 0 | 1 | No | L | | winutil |
| 45 | Disable transparency | same | `EnableTransparency` (DWORD) | 0 | 1 | No | L | Minor GPU saving; cosmetic. — UNVERIFIED (Win11Debloat lists `-DisableTransparency`) | [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| 46 | Disable window snapping entirely | HKCU `Control Panel\Desktop` | `WindowArrangementActive` (**REG_SZ**) | "0" | "1" | No | S | Heavy-handed; most users want #47 instead. | winutil |
| 47 | Snap layouts flyout on maximize-button hover off | HKCU `Adv` | `EnableSnapAssistFlyout` (DWORD) | 0 | 1 | No | E | — key UNVERIFIED; feature `-DisableSnapLayouts` in Win11Debloat | Win11Debloat |
| 48 | Snap suggestions (Snap Assist) off | HKCU `Adv` | `SnapAssist` (DWORD) | 0 | 1 | No | E | — key UNVERIFIED; feature `-DisableSnapAssist` in Win11Debloat | Win11Debloat |
| 49 | Disable "Let's finish setting up your device" (SCOOBE) | HKCU `Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement` | `ScoobeSystemSettingEnabled` (DWORD) | 0 | absent/1 | No | L | Note: **not** under Explorer\Advanced. | [ElevenForum (via search)](https://www.elevenforum.com/t/enable-or-disable-lets-finish-setting-up-your-device-in-windows-11.5205/post-102516) |
| 50 | NumLock on at sign-in | HKCU `Control Panel\Keyboard` and `HKU\.DEFAULT\Control Panel\Keyboard` (logon screen; needs admin) | `InitialKeyboardIndicators` (**REG_SZ**) | "2" | "0" per winutil (often "2147483648" on OEM images) | HKU\.DEFAULT: Yes | R/S | Fast Startup can preserve the previous state. **Always store the actual original string.** | winutil |
| 51 | Verbose sign-in/shutdown status | HKLM `SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System` | `VerboseStatus` (DWORD) | 1 | absent | Yes | R | Diagnostic; harmless. | winutil |
| 52 | Detailed BSOD info | HKLM `SYSTEM\CurrentControlSet\Control\CrashControl` | `DisplayParameters` (DWORD) | 1 | absent/0 | Yes | R | Shows stop-code parameters. | winutil |
| 53 | Show full path in title bar | HKCU `Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState` | `FullPath` (DWORD) | 1 | 0 | No | E | Limited visible effect in tabbed Explorer (shows in taskbar/Alt-Tab labels). — UNVERIFIED (prior knowledge) | — |
| 54 | Hide Recent files in Home/Quick access | HKCU `Software\Microsoft\Windows\CurrentVersion\Explorer` | `ShowRecent` (DWORD) | 0 | 1 | No | E | — UNVERIFIED (prior knowledge) | — |
| 55 | Hide Frequent folders | same | `ShowFrequent` (DWORD) | 0 | 1 | No | E | — UNVERIFIED (prior knowledge) | — |
| 56 | Compact view (less padding) | HKCU `Adv` | `UseCompactMode` (DWORD) | 1 | 0 | No | E | — UNVERIFIED (prior knowledge) | — |
| 57 | Show "This PC" on desktop | HKCU `Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel` | `{20D04FE0-3AEA-1069-A2D8-08002B30309D}` (DWORD) | 0 | absent/1 | No | E (F5 desktop) | — UNVERIFIED (prior knowledge) | — |
| 58 | Stop Windows auto-deleting the thumbnail cache | HKLM `SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches\Thumbnail Cache` (+ the same path under `WOW6432Node`) | `Autorun` (DWORD) | 0 | 1 | Yes | L | Stops Storage Sense/maintenance from wiping thumbnails, so large photo folders reopen faster. The cache can grow. — UNVERIFIED (prior knowledge) | — |

- Bing results in Explorer/Start search are already covered by the existing `DisableSearchBoxSuggestions` policy. — [Windows Latest](https://windowslatest.com/2026/02/06/how-i-disabled-13-ai-features-in-windows-11-safely-no-third-party-apps-needed)
- Visual Effects "custom" mode: `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects\VisualFXSetting` (DWORD) 3 = custom, orig 1. — [winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json)

### Inferences
- About half the Explorer tweaks are UNVERIFIED this session but have been used by tweakers for years. SysForge should confirm each on a test VM by toggling the Settings UI and diffing the registry (Procmon/regshot) before shipping.

### Gaps
- No primary Microsoft source fetched for #45, #47, #48 or #53–58.

---

## 5. Notifications

### Takeaway
Global toast and Notification Center switches are documented in winutil. The finer-grained "tips & suggestions" and lock-screen notification values were not verified this session. Focus/Do Not Disturb is stored in an opaque CloudStore blob and is **not suitable** for a registry tweak manager.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Notes | Source |
|---|---|---|---|---|---|---|---|---|---|
| 59 | Disable all toast notifications | HKCU `Software\Microsoft\Windows\CurrentVersion\PushNotifications` | `ToastEnabled` (DWORD) | 0 | 1 | No | S/E | Heavy: also hides security and app alerts. Opt-in only. | winutil |
| 60 | Remove Notification Center and calendar flyout | HKCU `Software\Policies\Microsoft\Windows\Explorer` | `DisableNotificationCenter` (DWORD) | 1 | absent | Elevation for HKCU\Policies | S | **Also removes the calendar flyout on 24H2.** Opt-in only. | winutil |
| 61 | Disable "Get tips and suggestions when using Windows" | HKCU `Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.Suggested` | `Enabled` (DWORD) | 0 | absent | No | L | — UNVERIFIED (prior knowledge) | — |
| 62 | Disable notifications on the lock screen | HKCU `Software\Microsoft\Windows\CurrentVersion\Notifications\Settings` | `NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK` (DWORD) | 0 | absent (=1) | No | L | Privacy-positive. — UNVERIFIED (prior knowledge) | — |
| 63 | Disable Windows welcome experience after updates | HKCU CDM | `SubscribedContent-310093Enabled` (DWORD) | 0 | 1 | No | L | May overlap SysForge's existing CDM set. — UNVERIFIED | — |

### Gaps
- Focus/DND state is not stored as a simple registry value. I found no reliable source for a clean key, so exclude it.

---

## 6. Performance, power & Windows Update

### Takeaway
Real, documented wins are Windows Update control (no auto-restart with a signed-in user, excluding drivers, Delivery Optimization mode) and Fast Startup or hibernation choices. Power-throttling, SvcHost split, and Prefetch/Superfetch tweaks are placebo or harmful on SSD systems. Feature-update deferral via policy is Pro+ only.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Impact / risk | Source |
|---|---|---|---|---|---|---|---|---|---|
| 64 | No auto-restart while users are signed in | HKLM `SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU` | `NoAutoRebootWithLoggedOnUsers` (DWORD) | 1 | absent | Yes | L/R | "If set to 1, Automatic Updates doesn't automatically restart a computer while users are logged on." Updates can stay pending longer, delaying security fixes. Policy keys override local admin preferences; removing them restores the user's settings. | [MS Learn: Manage additional WU settings](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings) |
| 65 | Exclude drivers from Windows Update | HKLM `SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate` | `ExcludeWUDriversInQualityUpdate` (DWORD) | 1 | absent | Yes | L | Supported since 1607. Avoids WU replacing GPU/vendor drivers, but the user must update drivers manually. | [MS Learn WU settings](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings) |
| 66 | Auto-update mode: notify before download | HKLM `...\WindowsUpdate\AU` | `AUOptions` (DWORD) | 2 (notify) or 3 (auto-download, notify install) | absent | Yes | L | **Risk:** users may postpone security updates indefinitely. Prefer #64. Do **not** use `NoAutoUpdate=1`. | [MS Learn WU settings](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings) |
| 67 | Pin feature version (defer upgrades) | HKLM `SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate` | `TargetReleaseVersion`=1 (DWORD), `ProductVersion`="Windows 11" (SZ), `TargetReleaseVersionInfo`="25H2" (SZ) | as listed | absent | Yes | L | **Pro/Ent/Edu (Windows Update for Business).** Not honored on Home. Must be updated before the pinned version reaches end of service. Alternative: `DeferFeatureUpdates`=1 + `DeferFeatureUpdatesPeriodInDays` (0–365). — UNVERIFIED this session (waas-configure-wufb not fetched) | — |
| 68 | Delivery Optimization: no peer-to-peer | HKLM `SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization` | `DODownloadMode` (DWORD) | 0 (HTTP only) or 1 (LAN peers only) | absent | Yes | L | 0 = no uploads to other PCs. 1 keeps LAN sharing (useful for multi-PC homes). | winutil; [Win11Debloat Features](https://github.com/Raphire/Win11Debloat/wiki/Features) |
| 69 | Disable Fast Startup | HKLM `SYSTEM\CurrentControlSet\Control\Session Manager\Power` | `HiberbootEnabled` (DWORD) | 0 | 1 | Yes | next shutdown | **Pros:** a real cold boot on every shutdown, fixes dual-boot/NTFS-lock and stale-driver issues, NumLock/driver state applies. **Cons:** slower cold boot. Neutral to good for desktops. — key UNVERIFIED this session; feature is in Win11Debloat `-DisableFastStartup` | Win11Debloat |
| 70 | Disable hibernation | HKLM `SYSTEM\CurrentControlSet\Control\Session Manager\Power` | `HibernateEnabled` (DWORD) | 0 | 1 | Yes | R | Frees hiberfil.sys (several GB) but **also disables Fast Startup and hybrid sleep**. Laptops lose hibernate-on-critical-battery. Winutil also hides the option: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\FlyoutMenuSettings\ShowHibernateOption=0` (orig 1). Prefer `powercfg /h off` for a clean removal. | winutil |
| 71 | Background apps off (per user) | HKCU `Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications` | `GlobalUserDisabled` (DWORD) | 1 | 0 | No | S | Store apps can't run in the background, which **breaks notifications for Phone Link, Mail, Teams (Store) and similar**. Small RAM/CPU savings. The global UI toggle is gone in Win11, which now uses per-app settings. | winutil |
| 72 | Visual effects: individual keys instead of UserPreferencesMask | HKCU `Adv` `TaskbarAnimations`=0, `ListviewAlphaSelect`=0, `ListviewShadow`=0 (DWORD); HKCU `Control Panel\Desktop\WindowMetrics` `MinAnimate`="0" (SZ); `VisualFXSetting`=3 (custom) | as listed | 1/"1"; VisualFXSetting 1 | No | S | Snappier feel on weak GPUs; cosmetic otherwise. **Avoid writing `UserPreferencesMask`** (binary bitfield; a wrong mask corrupts many UI settings). Only VisualFXSetting is verified (winutil); the other keys are UNVERIFIED this session. | winutil |
| 73 | Disable power throttling | HKLM `SYSTEM\CurrentControlSet\Control\Power\PowerThrottling` | `PowerThrottlingOff` (DWORD) | 1 | absent | Yes | R | **FLAG: mostly placebo** on desktops using a high-performance/Best performance plan. Hurts battery on laptops. — UNVERIFIED (prior knowledge) | — |
| 74 | SvcHostSplitThresholdInKB | HKLM `SYSTEM\CurrentControlSet\Control` | `SvcHostSplitThresholdInKB` (DWORD) | (RAM in KB) | 0x380000 | Yes | R | **FLAG: placebo.** It only merges svchost processes (lower count in Task Manager), giving up fault isolation for negligible RAM. Don't ship, or ship as "cosmetic". — UNVERIFIED (prior knowledge) | — |
| 75 | Prefetch/Superfetch | HKLM `SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters` | `EnablePrefetcher` / `EnableSuperfetch` | — | 3 | — | — | **FLAG: do NOT disable on SSD or HDD.** Windows already tunes SysMain for SSDs, and disabling slows app launch and boot. Exclude from SysForge. — UNVERIFIED (prior knowledge) | — |
| 76 | Reserved storage | (not a registry tweak) `DISM /Online /Set-ReservedStorageState /State:Disabled` | — | — | Enabled | Yes | L | Frees about 7 GB. Fails while an update is pending. Can make updates fail on low-space disks. Better as a "command action" than a registry tweak. — UNVERIFIED (prior knowledge) | — |

- The `Allow Windows updates to install before initial user sign-in` value `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Orchestrator\ScanBeforeInitialLogonAllowed=1` is VM-provisioning only. Microsoft warns it can hurt performance on normal devices, so **don't ship it**. — [MS Learn WU settings](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings)

### Inferences
- WU policy values (#64–68) take effect without a reboot once WU re-reads policy. SysForge should show "Managed by your organization" expectations in Settings > Windows Update.
- Mark #67 Pro-only in the UI and grey it out on Home.

### Gaps
- Not verified: whether Home edition honors `NoAutoRebootWithLoggedOnUsers` and `ExcludeWUDriversInQualityUpdate`. Many sources say Home ignores WUfB deferral policies, but no primary source was fetched.

---

## 7. Network

### Takeaway
No network registry tweak in this list gives a reliable gaming or general performance improvement. Nagle tweaks are placebo for most games, which use UDP or set TCP_NODELAY themselves. Fully disabling IPv6 is explicitly harmful, and preferring IPv4 is the safe alternative. DNS-over-HTTPS is better handled through Settings than raw registry.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Verdict | Source |
|---|---|---|---|---|---|---|---|---|---|
| 77 | Disable Nagle (per interface) | HKLM `SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{GUID}` | `TcpAckFrequency`=1, `TCPNoDelay`=1 (DWORD) | 1 | absent | Yes | R | **FLAG: placebo for most games.** It affects only TCP on that NIC. Ship as "legacy/advanced" if at all. — UNVERIFIED (prior knowledge) | — |
| 78 | Prefer IPv4 over IPv6 (instead of disabling) | HKLM `SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters` | `DisabledComponents` (DWORD) | 0x20 (32) | 0 / absent | Yes | R | Safe alternative. **0xFF (255, "disable IPv6") is HARMFUL**: Microsoft does not support it and it breaks some Windows components and HomeGroup-era features. Winutil offers both 255 and 32. Teredo-only disable = 1. | winutil; Microsoft guidance "Configure IPv6 for advanced users" (not fetched this session) |
| 79 | DNS over HTTPS policy | HKLM `SOFTWARE\Policies\Microsoft\Windows NT\DNSClient` | `DoHPolicy` (DWORD) | 2 (allow) / 3 (require) | absent | Yes | R | **Risk:** 3 breaks name resolution if the configured DNS server isn't a known DoH server. Prefer the Settings UI (per-adapter "DNS over HTTPS: On"). — UNVERIFIED (prior knowledge) | — |

- Network discovery is controlled by firewall rule groups and services (FDResPub, fdPHost), not a single registry value, so it is **not suitable** for a registry tweak manager. — UNVERIFIED (prior knowledge)

### Gaps
- No Microsoft primary source fetched for the IPv6 guidance or the DoH policy value names.

---

## 8. Gaming

### Takeaway
Game Bar controller integration is documented by Microsoft (`UseNexusForGameBarEnabled`). Windowed-game optimizations (flip-model upgrade for DX10/11) are a real, Microsoft-endorsed latency improvement stored in a shared REG_SZ that must be edited carefully. Disabling fullscreen optimizations globally has mixed evidence and is not recommended as a default.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Notes | Source |
|---|---|---|---|---|---|---|---|---|---|
| 80 | Controller Xbox button doesn't open Game Bar | HKCU `Software\Microsoft\GameBar` | `UseNexusForGameBarEnabled` (DWORD) | 0 | 1 | No | L | Microsoft-documented. | [MS Learn settings ref](https://learn.microsoft.com/en-us/windows/apps/develop/settings/settings-windows-11) |
| 81 | Disable Game Bar capture | HKCU `Software\Microsoft\Windows\CurrentVersion\GameDVR` | `AppCaptureEnabled` (DWORD) | 0 | 1 | No | L | Complements the existing GameDVR tweak. Policy version: `HKLM\SOFTWARE\Policies\Microsoft\Windows\GameDVR\AllowGameDVR=0`. — key names UNVERIFIED this session; Win11Debloat `-DisableDVR` uses policies | Win11Debloat |
| 82 | Optimizations for windowed games ON | HKCU `Software\Microsoft\DirectX\UserGpuPreferences` | `DirectXUserGlobalSettings` (**REG_SZ**, semicolon list) | add `SwapEffectUpgradeEnable=1;` | absent or other tokens (e.g. `AutoHDREnable=…;`, `VRROptimizeEnable=…;`) | No | A (restart game) | **Must parse and merge tokens, not overwrite.** Turning on Auto HDR forces this on. Lowers latency and enables Auto HDR/VRR for DX10/11 windowed games. | [Microsoft Support](https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952); [ElevenForum](https://www.elevenforum.com/t/turn-on-or-off-optimizations-for-windowed-games-in-windows-11.4943/) |
| 83 | Disable fullscreen optimizations globally | HKCU `System\GameConfigStore` | `GameDVR_FSEBehaviorMode`=2, `GameDVR_HonorUserFSEBehaviorMode`=1, `GameDVR_FSEBehavior`=2, `GameDVR_DXGIHonorFSEWindowsCompatible`=1 (DWORD) | as listed | 0 / absent | No | S | **FLAG: mixed evidence.** It can help a few old DX9 titles but removes flip-model benefits and Alt-Tab speed. Per-exe compatibility checkbox is safer. Not a default. — UNVERIFIED (prior knowledge) | — |

### Gaps
- Not verified: whether windowed optimizations are on by default on 24H2/25H2 for new installs.

---

## 9. Security-positive tweaks

### Takeaway
PUA blocking, SmartScreen, and LSA protection are the strongest additions. For LSA, SysForge must use `RunAsPPL=2` (no UEFI lock), because `RunAsPPL=1` writes a UEFI variable that **cannot be reverted via registry**. PUA protection defaults to **Audit mode (2)**, not block, on unmanaged devices with current security intelligence.

### Cited Findings

| # | Tweak | Hive / key | Value (type) | Set | Default | Admin | Apply | Notes | Source |
|---|---|---|---|---|---|---|---|---|---|
| 84 | LSA protection (LSASS as PPL), no UEFI lock | HKLM `SYSTEM\CurrentControlSet\Control\Lsa` | `RunAsPPL` (DWORD) | **2** | absent (auto-enabled only on new 22H2+ installs that are enterprise-joined and HVCI-capable) | Yes | R | 2 = enforced without a UEFI variable (22H2+). Revert by setting 0 or deleting, then reboot. **Never use 1** (UEFI lock; needs Microsoft's LsaPplConfig.efi opt-out tool). **Compatibility risk:** unsigned LSA plug-ins (smart-card drivers, password filters, some VPN/AV) fail to load. Check CodeIntegrity events 3033/3063; audit events 3065/3066 are on by default in 22H2+. | [MS Learn: Configure added LSA protection](https://learn.microsoft.com/en-us/windows-server/security/credentials-protection-and-management/configuring-additional-lsa-protection) |
| 85 | Defender PUA protection = Block | HKLM `SOFTWARE\Policies\Microsoft\Windows Defender` | `PUAProtection` (DWORD) | 1 (2 = audit) | Audit mode (2) for unmanaged devices on security intelligence ≥ 1.329.495.0 | Yes | L | Supported equivalent: `Set-MpPreference -PUAProtection Enabled`. The registry path is the GPO "Configure detection for potentially unwanted applications". The value name is UNVERIFIED this session; the MS page gives the GPO and PowerShell routes only. | [MS Learn PUA](https://learn.microsoft.com/en-us/defender-endpoint/detect-block-potentially-unwanted-apps-microsoft-defender-antivirus) |
| 86 | Edge SmartScreen PUA blocking | HKLM `SOFTWARE\Policies\Microsoft\Edge` | `SmartScreenPuaEnabled` (DWORD) | 1 | absent (off by default in Edge) | Yes | A | Microsoft says Edge PUA protection is off by default. | [MS Learn PUA](https://learn.microsoft.com/en-us/defender-endpoint/detect-block-potentially-unwanted-apps-microsoft-defender-antivirus) |
| 87 | Windows SmartScreen for apps/files on (policy) | HKLM `SOFTWARE\Policies\Microsoft\Windows\System` | `EnableSmartScreen`=1 (DWORD), `ShellSmartScreenLevel`="Warn" (SZ) | as listed | absent (on by default via the user setting) | Yes | L | Locks the setting on. — UNVERIFIED (prior knowledge) | — |
| 88 | Block WPBT (firmware-injected executables) | HKLM `SYSTEM\CurrentControlSet\Control\Session Manager` | `DisableWpbtExecution` (DWORD) | 1 | absent | Yes | R | Blocks OEM firmware from dropping executables at boot. Can break OEM anti-theft (e.g. Absolute) or vendor auto-installers (prior knowledge). | winutil |
| 89 | Controlled Folder Access (optional) | HKLM `SOFTWARE\Policies\Microsoft\Windows Defender\Windows Defender Exploit Guard\Controlled Folder Access` | `EnableControlledFolderAccess` (DWORD) | 1 (2 = audit) | absent | Yes | L | Ransomware protection, but **blocks many legitimate apps and games writing to Documents** (save games). Opt-in only. — UNVERIFIED (prior knowledge) | — |
| 90 | SMBv1 | (feature) `SMB1Protocol` optional feature; server key `HKLM\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters\SMB1`=0 | — | 0 | Not installed on clean Win11 | Yes | R | Mostly a **check-only** item on Win11. Report status rather than writing. — UNVERIFIED (prior knowledge) | — |

- Also relevant: VBS and Credential Guard are enabled by default since 22H2 on hardware that meets requirements, and complement LSA protection. — [MS Learn LSA](https://learn.microsoft.com/en-us/windows-server/security/credentials-protection-and-management/configuring-additional-lsa-protection)
- Tamper Protection note: Defender policy registry values may be ignored or reverted when Tamper Protection is on. — UNVERIFIED (prior knowledge)

### Inferences
- For a "restore originals" tool, LSA value 2 is the only safe choice. SysForge should refuse to write `RunAsPPL=1`.

---

## 10. Commonly recommended tweaks that are harmful or placebo (do NOT ship, or ship only with a strong warning)

### Takeaway
Many popular "performance" registry tweaks are either ignored by modern Windows (placebo) or remove security protections. A responsible tweak manager should show them in a "Myths" list with explanations rather than offering them as toggles.

### Cited Findings
Unless a source is given, the reasons below are UNVERIFIED (prior knowledge) and were not re-fetched this session.

| Tweak | Key / value | Verdict | Reason |
|---|---|---|---|
| Disable Defender | `HKLM\SOFTWARE\Policies\Microsoft\Windows Defender\DisableAntiSpyware=1` | **Harmful + mostly ignored** | Ignored on modern Defender platforms and blocked by Tamper Protection. Leaves the system without AV if it does work. |
| Disable UAC | `HKLM\...\Policies\System\EnableLUA=0` | **Harmful** | Every process runs with full admin. Breaks UWP/Store apps and some Settings pages. Needs a reboot. |
| Disable Spectre/Meltdown mitigations | `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\FeatureSettingsOverride=3`, `FeatureSettingsOverrideMask=3` | **Harmful** | Re-opens speculative-execution vulnerabilities (Microsoft KB4072698 guidance). Gains are negligible on modern CPUs with hardware mitigations. |
| Disable Windows Update service | `HKLM\SYSTEM\CurrentControlSet\Services\wuauserv\Start=4` | **Harmful + self-reverting** | WaaSMedicSvc repairs it. No security patches in the meantime. Use #64–67 instead. |
| `NoAutoUpdate=1` | `...\WindowsUpdate\AU` | **Harmful** | Documented as "Automatic Updates is disabled", so security updates stop ([MS Learn](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings)). |
| Disable SysMain (Superfetch) | service Start=4 / `EnableSuperfetch=0` | **Harmful on HDD, placebo on SSD** | Slower app launch and boot. Windows already adapts it to SSDs. |
| Disable paging file | `PagingFiles` = "" | **Harmful** | Lower commit limit leads to out-of-memory app crashes, no crash dumps, and some games/apps refuse to run. |
| LargeSystemCache=1 | `...\Memory Management` | **Harmful/placebo on desktops** | Server-oriented setting. Starves app working sets and has caused memory pressure with some drivers. |
| IoPageLockLimit | `...\Memory Management` | **Placebo** | Not used since Windows XP SP1/Server 2003. |
| DisablePagingExecutive=1 | `...\Memory Management` | **Placebo** | Negligible on modern RAM sizes. Can only hurt under memory pressure. |
| SvcHostSplitThresholdInKB | `HKLM\SYSTEM\CurrentControlSet\Control` | **Placebo** | Cosmetic process-count reduction with less fault isolation (see #74). |
| PowerThrottlingOff | see #73 | **Mostly placebo** | Only affects background EcoQoS scheduling. Hurts battery. |
| Win32PrioritySeparation custom values | `HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl` | **Placebo** | Default (2) already favors foreground. Measured gains are within noise. |
| ClearPageFileAtShutdown=1 | `...\Memory Management` | **Not performance**; slows shutdown | A security setting only. |
| Disable TCP autotuning | `netsh int tcp set global autotuninglevel=disabled` | **Harmful** | Caps throughput on high-bandwidth or high-latency links. |
| Disable IPv6 (DisabledComponents=0xFF) | see #78 | **Harmful** | Unsupported by Microsoft. Use 0x20 if needed (winutil offers both). |
| Nagle (TcpAckFrequency/TCPNoDelay) | see #77 | **Placebo** for most games | Games use UDP or set TCP_NODELAY themselves. |
| Disable Prefetch | see #75 | **Harmful** | |
| `IsEducationEnvironment=1` | see #24 | **Hack** | Fakes an education environment to unlock HideRecommendedSection. Side effects unknown. |
| `TurnOffWindowsCopilot` on 24H2+ | see #11 | **Placebo** | Deprecated; doesn't affect the new Copilot app ([MS Learn](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai)). |
| `TaskbarMn` (Chat), `ShowCopilotButton` on 24H2+ | see #37, #38 | **Placebo/obsolete** | The features were removed or changed ([Win11Debloat](https://github.com/Raphire/Win11Debloat/wiki/Features)). |
| `RunAsPPL=1` | see #84 | **Not reversible via registry** | Writes a UEFI variable that needs a Microsoft EFI tool to remove ([MS Learn](https://learn.microsoft.com/en-us/windows-server/security/credentials-protection-and-management/configuring-additional-lsa-protection)). |
| `AllowRecallEnablement=0` | see #2 | **Semi-reversible** | Removes Recall bits and deletes snapshots ([MS Learn](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai)). |

### Inferences (implementation guidance for SysForge)
- **Absent vs. zero:** many defaults are "value absent". Restore must delete the value, and delete the key if SysForge created it, as winutil's `<RemoveEntry>` does ([winutil](https://raw.githubusercontent.com/ChrisTitusTech/winutil/main/config/tweaks.json)). Snapshot the existence, type and data before each write.
- **Shared values** (`SettingsPageVisibility`, `DirectXUserGlobalSettings`, `InitialKeyboardIndicators`) need token-level merge and un-merge, not a whole-value overwrite.
- **Policy keys (`SOFTWARE\Policies`)** override user settings and gray out the matching Settings UI. Deleting the policy restores the user's previous choice ([MS Learn WU settings](https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings) states this for WU). `HKCU\Software\Policies` is normally read-only for standard users, so writing it needs elevation. — UNVERIFIED (prior knowledge)
- **Edition gating:** CSP pages list editions per policy. Pro is excluded for RemoveMicrosoftCopilotApp, DisableSettingsAgent and the Recall tuning policies ([MS Learn WindowsAI CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai)). SysForge should read `EditionID` and grey out non-applicable tweaks.

### Gaps
- Most "myth" explanations above are from prior knowledge. A primary source was fetched only for NoAutoUpdate, TurnOffWindowsCopilot, RunAsPPL=1 and AllowRecallEnablement. Before publishing, the report writer should cite Microsoft KB4072698 (Spectre), the Microsoft IPv6 configuration guidance, and the Defender Tamper Protection docs.
- The research budget didn't allow fetching ElevenForum tutorials for each UNVERIFIED Explorer/notification key. Verify each by toggling the Settings UI on a 24H2/25H2 VM and diffing the registry.
