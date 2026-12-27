# ChanduLocker
Right-click folder locker for Windows 10/11.

- Build: `powershell -ExecutionPolicy Bypass -File .\BUILD.ps1` (needs Rust stable and its Windows linker)
- Install: `powershell -ExecutionPolicy Bypass -File .\INSTALL.ps1`
- Remove: `powershell -ExecutionPolicy Bypass -File .\UNINSTALL.ps1`

Eight segments; unavailable actions are grey. Arrows/Tab, Enter, Esc.
- Lock folder / Temporary unlock (relocks automatically) / Permanent unlock.
- Change password; Recovery (new password or permanent unlock).
- Quick lock: locks temporary sessions and asks passwords for other folders left unlocked.
- Auto lock: 1, 5 (default), 10, 30 minutes or disabled. Settings: auto lock, sign-in Quick lock, about.
Running the EXE without a folder opens Settings.
"Inactivity" means no file changes; reading does not count. A relocked folder keeps its password and recovery key.
## Integration
INSTALL.ps1 adds a folder menu entry, a Send to shortcut and, on Windows 11, a first-level menu package (chandu_shell.dll + signed ChanduLocker.msix).
Certificate: self-signed CN=ChanduLocker, added to LocalMachine\TrustedPeople (one admin prompt), removed by UNINSTALL.ps1. Its private key was deleted after signing. It expires after 3 years.

| File manager | How | Tested |
|---|---|---|
| Explorer, Windows 11 | first-level menu | no |
| Explorer, Windows 10 | right-click menu | no |
| Rusty Files | More options (per its README) | no |
| Directory Opus, Total Commander, Files | expected in their Windows shell menu, else Send to | no |

For a custom button, run `"%LOCALAPPDATA%\ChanduLocker\ChanduLocker.exe" "<folder>" [lock|unlock|password|recovery|quick|permanent|autolock|settings]`, using the manager's folder placeholder. No file manager's settings are changed.

## Project documentation
See docs/ for architecture, implementation, development, testing and roadmap.

## Project documentation
See docs/PROJECT_AUDIT.md for the source inventory and docs/ for architecture, implementation, development and testing documentation.
