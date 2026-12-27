# Tests
This version was COMPILED ONLY (GNU cross-build for Windows, including the test binary). Neither the program nor any test has been run.
Results from the earlier version do not apply to this code.

Run on Windows: `cargo test --release` (round trip, wrong secrets, password change, recovery, corruption, interrupted states, relock, user files with old temporary names).
No automated test for: disk space, vault replacement under a sharing violation, metadata, data streams, install/uninstall, UI.

Manual check on a disposable folder: install, lock, change password, recover, permanently unlock, compare with a copy, uninstall.

## Integration (not run)
On Windows 11: install; check the first-level entry, a path with spaces and non-English characters, a nested folder, a multi-selection (entry hidden); uninstall and confirm the entry, package and certificate are gone.
The package is built with Microsoft makemsix and signed with osslsigncode on Linux. Checked there: CRC and size of every entry, signature, publisher match, makemsix unpack. Windows has not installed this build. The previous build failed on Windows 11 (0x80073CF0): the signer corrupted [Content_Types].xml.
