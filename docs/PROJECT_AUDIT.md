# ChanduLocker — Source and Design Audit

## Repository identity
- Repository: chanduchowdary8978/ChanduLocker
- Language: Rust 2021.
- Workspace: root ChanduLocker package plus shell/ COM DLL.
- Main source: src/lib.rs, src/ui.rs and src/win.rs.

## System design
Folder selection -> validation -> random data key -> separate password/recovery wrapping -> authenticated chunk encryption -> temporary vault -> read-back authentication and source comparison -> vault commit -> original-file removal.

Unlock authenticates the vault before restoring files and verifies restored content before removing the vault.

## Major implementation areas
- Cryptographic vault engine and filesystem transaction: src/lib.rs
- Windows UI and temporary-session lifecycle: src/ui.rs
- Windows file operations and notifications: src/win.rs
- Explorer context-menu COM server: shell/src/lib.rs
- Build and install lifecycle: BUILD.ps1, INSTALL.ps1, UNINSTALL.ps1

## Dependency baseline
aes-gcm, argon2, getrandom, zeroize, windows-sys, windows and windows-core; exact versions in Cargo.lock.

## Design contribution and implementation authorship
The project owner directed the product, lock/unlock state model, security expectations, recovery flows, Windows integration and iterative refinement. AI coding tools generated the source code. See AI_ASSISTED_DEVELOPMENT.md.

## Verification boundary
TESTS.md says this source revision was compiled only in a GNU Windows cross-build; neither the program nor test suite was run. MSVC build, installer, shell extension and manual Windows flows remain to be validated. The security design is not independently audited.
