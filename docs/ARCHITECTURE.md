# ChanduLocker Architecture

## Inspected source tree
```text
BUILD.ps1
Cargo.lock
Cargo.toml
INSTALL.ps1
README.md
SECURITY.md
TESTS.md
UI_REDESIGN_NOTES.md
UNINSTALL.ps1
package\AppxManifest.xml
shell\Cargo.toml
shell\src\lib.rs
src\lib.rs
src\main.rs
src\ui.rs
src\win.rs
``` 

## Dependency manifests
### Cargo.toml
```text
[workspace]
members = ["shell"]

[package]
name = "ChanduLocker"
version = "0.1.0"
edition = "2021"
[dependencies]
aes-gcm = { version = "0.10.3", features = ["zeroize"] }
argon2 = { version = "0.5.3", features = ["zeroize"] }
getrandom = "0.2"
zeroize = "1"
[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.52", features = ["Win32_Foundation","Win32_Graphics_Gdi","Win32_UI_WindowsAndMessaging","Win32_UI_Input_KeyboardAndMouse","Win32_System_LibraryLoader","Win32_System_Threading","Win32_Security","Win32_Storage_FileSystem"] }
[profile.dev.package."*"]
opt-level = 3
[profile.release]
opt-level = "z"
lto = true
strip = true
codegen-units = 1
panic = "abort"
[profile.release.package.argon2]
opt-level = 3
[profile.release.package.blake2]
opt-level = 3

```
### Cargo.toml
```text
[package]
name = "chandu_shell"
version = "0.1.0"
edition = "2021"
[lib]
crate-type = ["cdylib"]
[dependencies]
windows-core = "0.58"
windows = { version = "0.58", features = ["implement","Win32_Foundation","Win32_System_Com","Win32_System_LibraryLoader","Win32_UI_Shell","Win32_UI_Shell_PropertiesSystem"] }

```

Document verified component responsibilities, interfaces, data flow and design decisions here.
