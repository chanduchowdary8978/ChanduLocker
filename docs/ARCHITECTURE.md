# ChanduLocker — System Architecture

## Design objective
A folder-protection lifecycle: select a folder, establish password and recovery access, seal it into an authenticated encrypted vault, permit temporary or permanent restoration, and relock when requested or when inactivity policy triggers.

The architecture separates the Rust vault engine from the Windows interaction layer.

## Components

| Component | Responsibility |
|---|---|
| src/main.rs | Windows entry point; starts the UI |
| src/ui.rs | Action wheel, credentials, temporary-session lifecycle, quick lock and settings |
| src/lib.rs | Vault format, key derivation/wrapping, encryption, verification, lock/unlock and password change |
| src/win.rs | Windows mutex guard, write-through rename, disk-space query, metadata, stream and idle checks |
| shell/src/lib.rs | COM IExplorerCommand implementation for Windows 11 Explorer |
| BUILD.ps1 | Locked Cargo test/build and distribution assembly |
| INSTALL.ps1 / UNINSTALL.ps1 | Shell integration, package/certificate lifecycle and rollback/removal |

## Lock flow

    Folder selection
      -> validate files and supported filesystem objects
      -> generate random data-encryption key (DEK)
      -> derive wrapping keys with Argon2id from password and recovery key
      -> wrap the DEK separately for both credentials
      -> encrypt directory/file records in 1 MiB chunks with AES-256-GCM
      -> write temporary vault and flush it
      -> authenticate and compare vault contents against originals
      -> commit vault through write-through rename
      -> remove originals only after verification

## Unlock flow

1. Read and validate the vault header.
2. Derive the wrapping key from password or recovery key.
3. Unwrap the data key.
4. Authenticate the complete record stream before writing plaintext.
5. Recreate directories and files through temporary files.
6. Restore supported timestamps and attributes.
7. Verify restored content against the vault.
8. Remove the vault only after successful restoration and verification.

Conflicting existing files are not silently overwritten.

## Cryptographic model

A fresh random data key is generated for each lock. Argon2id derives wrapping keys for password and recovery access. The data key is wrapped separately in the header. AES-256-GCM authenticates records; nonces use a counter under the per-seal body key. Key buffers use zeroizing containers where implemented.

This describes the source design; it is not an independent cryptographic audit.

## Filesystem transaction strategy

The engine creates a random temporary file exclusively, checks free space, rejects unsupported entries, checks file availability, flushes the vault, rescans the source and verifies the temporary vault byte-for-byte. It then commits the vault and removes source files. If the folder changes or verification fails, the temporary vault is removed and the source is retained. Partial source deletion is reported explicitly.

## Temporary unlock

The UI retains the session needed to relock a temporarily unlocked folder in a waiting process. Filesystem notifications observe name, size and last-write changes. When the configured idle period elapses or Quick lock is signalled, the engine seals the folder again. Reading a file does not count as a file change.

A crash, sign-out or shutdown can interrupt relocking; plaintext may remain until the folder is locked again.

## Windows shell integration

The Windows 11 shell DLL implements IExplorerCommand, exposes a menu command for a single selected folder and launches ChanduLocker.exe with that path. The installer also creates a Send To shortcut and a Windows directory shell verb.

## Trade-offs and limitations

- A single vault file simplifies representation but requires free space for the encrypted copy.
- Chunked authenticated encryption avoids loading entire folders into memory.
- Verification before source deletion prioritizes integrity over speed.
- Temporary unlock exposes plaintext while unlocked.
- Some metadata and filesystem features are unsupported; see SECURITY.md.
- Windows package and shell integration require real Windows testing.
