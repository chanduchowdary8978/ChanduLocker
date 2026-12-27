# ChanduLocker — Human-Designed Folder Protection, AI-Assisted Implementation

**A Windows folder-locking application with an encrypted vault workflow, recovery design, automatic relocking and Explorer integration.**

> **Engineering approach:** The project owner directed the product concept, system structure, feature set, interaction flows, security requirements, Windows integration approach and iterative refinement. AI coding tools generated the source code from those directions. This is human-directed system design with AI-assisted code generation—not a claim of manually authored source code.

## Product overview

ChanduLocker is a Windows 10/11 folder locker. It exposes folder actions through an eight-segment interface and supports locking, temporary unlock, permanent unlock, password changes, recovery, quick lock, auto-lock and settings.

The design combines a Rust vault engine, Windows-specific filesystem operations, a native Windows UI and a separate Windows 11 Explorer context-menu extension.

## System flow

    Explorer / Send To / direct launch
                  |
                  v
           ChanduLocker.exe
                  |
                  v
         Windows interaction layer
                  |
                  v
             Vault engine
        /       |        \
   Password  Recovery   Session
        \       |        /
                  |
                  v
          Authenticated vault
                  |
                  v
       Verify -> remove originals

Original files are removed only after the generated vault has been read back, authenticated and compared with the source files. Unlock authenticates the vault before restoring plaintext.

## Designed capabilities

- Lock a selected folder into a single encrypted vault file.
- Temporary unlock with a retained in-memory session and automatic relocking.
- Permanent unlock after credential verification.
- Separate password and recovery-key access paths.
- Change password without re-encrypting the entire encrypted body.
- Quick lock for active temporary sessions and folders left unlocked.
- Configurable inactivity-based auto-lock.
- Windows 10 context-menu and Send To integration.
- Windows 11 first-level Explorer menu through a native COM shell extension.
- Installation rollback logic and uninstall workflow.

## Security design and limits

The vault engine uses AES-256-GCM authenticated encryption, Argon2id-derived wrapping keys, random per-lock data keys, chunked records and a recovery key. It checks for unsupported filesystem cases such as links, cloud placeholders, read-only/special files and alternate data streams.

Ordinary file deletion is not secure erasure. Temporary unlock means plaintext is present while unlocked. Losing both password and recovery key means the data cannot be recovered. This project has not been independently security-audited. Read SECURITY.md before using it with important data.

## Build

    powershell -ExecutionPolicy Bypass -File .\BUILD.ps1

The build script runs cargo test --release --locked, builds the workspace and copies the executable and shell DLL into dist/. The current TESTS.md says this source revision was compiled only in a GNU Windows cross-build; neither the app nor test suite was run in that environment.

## Install and remove

    powershell -ExecutionPolicy Bypass -File .\INSTALL.ps1
    powershell -ExecutionPolicy Bypass -File .\UNINSTALL.ps1

Windows 11 package/certificate installation may require administrator approval. Review the installer before running it.

## Technology

Rust 2021, Cargo workspace, Windows APIs through windows-sys/windows-rs, AES-GCM, Argon2id and zeroize. The Windows 11 shell extension is a separate Rust cdylib.

## Documentation

- docs/ARCHITECTURE.md — system design and data flows
- docs/IMPLEMENTATION.md — features and source mapping
- docs/AI_ASSISTED_DEVELOPMENT.md — project-owner contribution model
- docs/DEVELOPMENT.md — build and install
- docs/TESTING.md — verification and manual test matrix
- docs/ROADMAP.md — future engineering priorities
- SECURITY.md — cryptographic and filesystem limitations

## Portfolio headline

**Human-Designed Folder Security · AI-Assisted Rust and Windows Implementation**
