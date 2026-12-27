# ChanduLocker — Human-Designed Folder Protection, AI-Assisted Implementation

**I designed the folder-protection model, vault lifecycle, security boundaries, recovery flows and Windows integration. AI coding tools generated the implementation under my direction.**

ChanduLocker is a Windows folder-locking application built around an encrypted vault. The engineering challenge I focused on was not simply encrypting files: it was designing a complete and recoverable lifecycle for locking, temporary access, relocking, permanent restoration and failure handling.

## What I designed

I defined the product behaviour and the end-to-end workflows for:
- Locking a selected folder into a single authenticated vault.
- Temporary unlock with an active session and automatic relocking.
- Permanent unlock after credential verification.
- Independent password and recovery-key access.
- Password changes without re-encrypting the encrypted file body.
- Quick lock and configurable inactivity-based relocking.
- Windows Explorer context-menu and Send To entry points.
- A Windows UI built around an eight-segment action wheel.
- Installation, rollback and uninstall behaviour for Windows integration.

## System architecture

The design separates the user-facing Windows shell, vault lifecycle orchestration, cryptographic engine and filesystem commit boundary. Credentials unlock a data key; they do not directly encrypt the file stream.

```mermaid
flowchart TB
    subgraph ENTRY["Windows entry points"]
      EX["Explorer context menu / Send To"]
      APP["Desktop application<br/>Action wheel · Settings"]
    end
    subgraph APP_LAYER["Application and lifecycle"]
      UI["User interaction"]
      SESSION["Session controller<br/>Temporary unlock · Auto-relock · Quick lock"]
      FLOW{"Requested operation"}
    end
    subgraph SECURITY["Credential and cryptographic boundary"]
      AUTH["Password / Recovery key"]
      KDF["Argon2id key derivation"]
      WRAP["Wrap / unwrap random data key"]
      ENGINE["Rust vault engine<br/>AES-256-GCM · Chunked records"]
    end
    subgraph STORAGE["Filesystem transaction boundary"]
      TEMP["Temporary vault / restore files"]
      VERIFY["Read-back authentication<br/>Content and metadata checks"]
      COMMIT["Commit verified result"]
      SOURCE["Original folder / final restored folder"]
    end
    EX --> UI
    APP --> UI
    UI --> SESSION --> FLOW
    FLOW -->|Lock| AUTH
    FLOW -->|Unlock / Restore| AUTH
    AUTH --> KDF --> WRAP --> ENGINE
    ENGINE --> TEMP --> VERIFY
    VERIFY -->|Valid| COMMIT
    VERIFY -->|Failure| TEMP
    COMMIT --> SOURCE
    SESSION -. relock trigger .-> FLOW
    classDef ui fill:#e8f1ff,stroke:#356ac3,color:#142b4d
    classDef crypto fill:#f1eaff,stroke:#7952b3,color:#30204b
    classDef transaction fill:#fff2d9,stroke:#b7791f,color:#4a3210
    classDef result fill:#e6f5ed,stroke:#27835a,color:#153d2b
    class EX,APP,UI,SESSION,FLOW ui
    class AUTH,KDF,WRAP,ENGINE crypto
    class TEMP,VERIFY transaction
    class COMMIT,SOURCE result
```

## Lock transaction

```mermaid
flowchart TD
    A["Select folder"] --> B["Validate files and filesystem cases"]
    B --> C["Generate random data-encryption key"]
    C --> D["Derive password and recovery wrapping keys"]
    D --> E["Wrap data key independently"]
    E --> F["Encrypt records in authenticated chunks"]
    F --> G["Write temporary vault"]
    G --> H["Read back and authenticate"]
    H --> I{"Vault matches source?"}
    I -->|No| X["Abort; preserve source"]
    I -->|Yes| J["Commit verified vault"]
    J --> K["Remove original files"]
    K --> L(["Lock complete"])
```

## Unlock and restore transaction

```mermaid
flowchart TD
    A["Select vault"] --> B["Validate vault header and format"]
    B --> C["Password or recovery credential"]
    C --> D["Derive wrapping key and unwrap data key"]
    D --> E["Authenticate encrypted records"]
    E --> F["Restore into temporary files"]
    F --> G["Verify restored content and metadata"]
    G --> H{"Restore valid and conflict-free?"}
    H -->|No| X["Abort; retain vault"]
    H -->|Yes| I["Commit restored folder"]
    I --> J["Remove vault"]
    J --> K(["Restore complete"])
```

**Integrity invariant:** destructive source/vault removal happens only after the replacement representation has been authenticated and verified.
## Lock workflow: integrity before source removal

1. Validate the selected folder and reject unsupported filesystem objects.
2. Generate a random data-encryption key for the lock operation.
3. Derive wrapping keys from the password and recovery key.
4. Wrap the same data key independently for both credential paths.
5. Encrypt directory and file records in chunks using authenticated encryption.
6. Write the result to a temporary vault file.
7. Read back and authenticate the vault, then compare it against the original source.
8. Commit the verified vault and only then remove the source files.

This ordering is a central design decision: the source is not supposed to be removed merely because encryption output was written. The generated vault must first pass verification.

## Unlock workflow: authenticate before restoring

1. Validate the vault header and format.
2. Derive a wrapping key from the supplied password or recovery key.
3. Unwrap the data key.
4. Authenticate the vault record stream before writing plaintext.
5. Restore files through temporary files and commit them.
6. Restore supported metadata and verify the restored content.
7. Remove the vault only after restoration succeeds.

Existing conflicting files are not silently overwritten.

## Engineering decisions and trade-offs

### 1. Separate data key from user credentials
A random per-lock data key encrypts the content. Password and recovery credentials independently wrap that key. This supports a recovery route and allows password changes by re-wrapping the data key instead of re-encrypting the complete vault body.

### 2. Authenticated encryption and chunked records
The vault uses AES-256-GCM and 1 MiB data chunks. Chunking avoids requiring the whole folder to be loaded into memory, while authenticated records allow corruption and tampering to be detected during reading.

### 3. Verify before destructive filesystem changes
The engine writes to a temporary file, flushes it, reads it back and checks it against the source before committing the vault and removing originals. This prioritizes data integrity over raw operation speed.

### 4. Temporary unlock is a distinct state
Temporary access is not treated as permanent decryption. The application retains the relock session, observes filesystem changes and triggers relocking after the configured inactivity interval or a Quick lock request. This improves convenience but cannot eliminate the period when plaintext exists on disk.

### 5. Keep Windows integration outside the vault format
The core vault logic, Windows filesystem operations, desktop UI and Explorer COM extension have separate responsibilities. This keeps cryptographic and file-format behaviour distinct from shell-specific integration.

### 6. Fail explicitly on unsupported filesystem cases
The implementation checks for conditions such as links, cloud placeholders, read-only/special files and alternate data streams rather than silently claiming to preserve every possible NTFS feature.

## Implementation structure

| Area | Responsibility |
|---|---|
| `src/lib.rs` | Vault format, key derivation/wrapping, encryption, verification, lock/unlock and password change |
| `src/ui.rs` | User interaction, credentials, action wheel, settings and temporary-session lifecycle |
| `src/win.rs` | Windows filesystem operations, write-through rename, metadata and change notifications |
| `shell/src/lib.rs` | Windows Explorer COM command integration |
| `BUILD.ps1` | Locked Cargo build and distribution assembly |
| `INSTALL.ps1`, `UNINSTALL.ps1` | Windows integration and removal lifecycle |

## Technology choices

Rust 2021, Cargo workspace, AES-256-GCM, Argon2id, zeroize and Windows APIs through windows-sys/windows-rs. The shell extension is a separate Rust cdylib.

## AI-assisted implementation

I designed the product behaviour, vault lifecycle, security expectations, recovery model, Windows integration and failure-handling requirements. AI coding tools generated the Rust and PowerShell implementation from that direction. I refined the requirements and implementation through review and testing. I do not claim to have manually written every source line.

## Build

```powershell
powershell -ExecutionPolicy Bypass -File .\BUILD.ps1
```

Install and uninstall scripts are documented in [Development](docs/DEVELOPMENT.md).

## Security and verification boundaries

Ordinary deletion is not secure erasure. Temporary unlock means plaintext is present while unlocked. Losing both password and recovery key means the data cannot be recovered. The project has not been independently security-audited.

The current [TESTS.md](TESTS.md) records that this source revision was compiled only in a GNU Windows cross-build; neither the application nor the test suite was run in that environment. MSVC release build, Windows installer and Explorer integration still require target-machine validation. See [SECURITY.md](SECURITY.md) and [Testing](docs/TESTING.md).

## Detailed engineering notes

- [System architecture](docs/ARCHITECTURE.md)
- [Feature implementation map](docs/IMPLEMENTATION.md)
- [AI-assisted development and my contribution](docs/AI_ASSISTED_DEVELOPMENT.md)
- [Development guide](docs/DEVELOPMENT.md)
- [Testing and verification](docs/TESTING.md)

**Portfolio theme: I design security-sensitive workflows and system boundaries; AI coding tools help implement the design as working software.**
