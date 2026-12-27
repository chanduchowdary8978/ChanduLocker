# ChanduLocker — Roadmap

## Current design baseline

Rust vault engine, Windows UI, temporary and permanent unlock workflows, password/recovery access, Quick lock, inactivity-based relocking and Windows Explorer integration.

## Engineering priorities

1. Run the full test suite on Windows MSVC and preserve logs.
2. Complete Windows integration testing for Explorer context menu, Send To, MSIX registration, certificate trust and uninstall cleanup.
3. Exercise crash/interruption recovery at every filesystem transaction boundary.
4. Test NTFS edge cases, cloud placeholders, reparse points, alternate streams, permissions and large folders.
5. Commission independent review of key derivation, vault format, nonce lifecycle, temporary plaintext exposure and recovery.
6. Improve backup guidance, disk-space estimation and recovery from partial source-file removal.
7. Improve accessibility, keyboard navigation, operation progress and error recovery.

These are future work items, not completed or verified features.
