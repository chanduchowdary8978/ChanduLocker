# ChanduLocker — Development and Build Guide

## Platform and toolchain
- Windows 10/11 for the intended application and shell integration.
- Rust stable toolchain, Cargo and rustup.
- Visual Studio Build Tools / Windows linker for the configured Windows target.
- PowerShell.
- Windows 11 package installation additionally requires the MSIX and certificate artifacts produced by the release packaging workflow.

## Build

From the repository root:

    powershell -ExecutionPolicy Bypass -File .\BUILD.ps1

The script runs cargo test --release --locked, builds the workspace in release mode and copies ChanduLocker.exe and chandu_shell.dll into dist/.

Direct commands:

    cargo test --release --locked
    cargo build --release --locked --workspace

## Install and uninstall

    powershell -ExecutionPolicy Bypass -File .\INSTALL.ps1
    powershell -ExecutionPolicy Bypass -File .\UNINSTALL.ps1

The installer checks distribution artifacts, backs up replaced files, creates shell integration and a Send To shortcut, and on Windows 11 installs the signed package and trusts the certificate with administrator approval. It attempts rollback if installation fails. Review scripts before execution.

## Workspace

- Root package: ChanduLocker vault engine and Windows executable.
- shell/: chandu_shell Windows COM shell-extension DLL.

Dependencies include aes-gcm, argon2, getrandom, zeroize, windows-sys, windows and windows-core. Exact resolved versions are in Cargo.lock.

## Safe development practice

Use disposable test folders. Never test destructive lock/unlock behaviour on the only copy of important data. Store the password and recovery key separately from the folder being tested.
