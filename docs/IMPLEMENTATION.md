# ChanduLocker — Feature and Implementation Map

## Folder lock
User flow: select folder → Lock → set password → save recovery key outside the folder → confirm → wait for vault operation.

src/ui.rs gathers credentials and confirms the operation. src/lib.rs::lock creates key material and delegates to seal. The engine recursively scans and sorts paths, rejects unsupported entries, checks free space and file availability, encrypts in chunks, writes a temporary vault, authenticates and compares it with originals, commits the vault and only then removes originals.

## Vault format and cryptography
Implemented in src/lib.rs:
- AES-256-GCM authenticated encryption.
- Argon2id key derivation.
- Random per-lock data-encryption key.
- Separate password and recovery-key wrapping slots.
- Tagged records for directories, files, chunks, metadata and terminal markers.
- 1 MiB data chunks and versioned vault headers.

A missing terminal record, truncated ciphertext or authentication failure is treated as corruption.

## Temporary unlock
User flow: Temporary unlock → authenticate → restore files → retain relock session. The UI records the session before restoration so an interrupted unlock can still be relocked. A waiting process observes filesystem changes and seals after the configured idle period. Relock failures are surfaced.

## Permanent unlock
Authenticate with password or recovery key → restore through temporary files → verify restored content → remove vault and protection record. Existing conflicting files are not silently overwritten.

## Password change and recovery
change_password re-wraps the data key with a new password and copies the encrypted body unchanged. Recovery remains a separate access route. The UI supports recovery-key-driven password change and permanent unlock.

## Quick lock and auto-lock
The UI exposes Quick lock and configurable inactivity intervals (1, 5, 10, 30 minutes or disabled). Windows events and filesystem notifications are used instead of tight polling. A sign-in option registers a Quick lock startup entry.

## Windows interaction layer
src/ui.rs implements the eight-segment action wheel, keyboard navigation and settings. src/win.rs provides folder-operation exclusion, write-through rename, free-space checks, file-idle checks, alternate-stream inspection, metadata capture/restore and change notifications.

## Explorer integration
shell/src/lib.rs is a separate COM DLL implementing IExplorerCommand. It exposes a command for one selected folder and starts the main executable with the selected path. INSTALL.ps1 installs executable, DLL, Send To shortcut and Windows shell/package registration; UNINSTALL.ps1 reverses those changes.

## Behaviour boundaries
- Ordinary deletion is not secure erasure.
- Temporary unlock means plaintext is present on disk until relocked.
- Links, cloud placeholders, read-only/special files and unsupported alternate data streams are refused.
- Access times, custom permissions, hard links and Zone.Identifier are not preserved as described in SECURITY.md.
- Losing both password and recovery key means the data cannot be recovered.
