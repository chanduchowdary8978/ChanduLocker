# ChanduLocker — Testing and Verification

## Automated test coverage in source

The Rust vault-engine tests include:
- lock/unlock round trips;
- wrong password and wrong recovery key;
- password change and recovery-key access;
- temporary relock while preserving credentials;
- corruption and truncation handling;
- interrupted operations and file restoration cases.

See the test module in src/lib.rs for exact assertions.

## Build script

BUILD.ps1 invokes:

    cargo test --release --locked
    cargo build --release --locked --workspace

## Current verification status

TESTS.md explicitly records that this source revision was **compiled only** using a GNU Windows cross-build, including the test binary. Neither the application nor the tests were run in that environment. The MSVC release build, Windows installer and Explorer integration were not executed there.

Do not describe Rust tests as passed until they have actually been run on the intended Windows toolchain.

## Manual Windows test matrix

Use a disposable folder with nested directories, empty directories, zero-byte files, large files and names containing spaces/non-English characters.

1. Lock with a password and store the recovery key outside the test folder.
2. Confirm the vault exists and originals are absent only after successful verification.
3. Try incorrect password and recovery key.
4. Temporarily unlock, modify a file, wait for auto-lock and verify relocking.
5. Trigger Quick lock.
6. Change password and verify old/new credential behaviour.
7. Recover using the recovery key.
8. Permanently unlock and compare restored file contents.
9. Test low disk space, open files, read-only files, links, cloud placeholders and alternate data streams.
10. Install/uninstall and verify Explorer menus, Send To shortcut, package and certificate cleanup.

Record Windows version, Rust target/toolchain, command, exit code and output. Cross-compilation is not runtime validation.
