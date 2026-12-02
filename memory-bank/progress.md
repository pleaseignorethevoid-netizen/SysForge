# Progress
## Works
- Cleaner, Disk, Startup, Boost, Tweaks, Maintenance, Claude assistant, Jarvis (wired, untested E2E).
- Build + 12 tests green on Windows.
## Left to build
- Maintenance tasks: WU reset, WMI verify, battery/energy/sleep reports, disk health, Defender scan + sig update, winget upgrade, Store reset, spooler reset, hibernation reduced/off, CompactOS query, gpupdate, mdsched, DISM analyze, gentle component cleanup.
- Confirm prompts for destructive tasks.
- System Health page: RAM, uptime, Get-PhysicalDisk, Get-MpComputerStatus, pending-reboot keys, battery XML, Memory Integrity.
## Known issues
- Jarvis download/chat never tested end-to-end.
- `--features gpu` build fails (Vulkan shaders-gen configure).
