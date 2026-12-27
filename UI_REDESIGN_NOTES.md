# ChanduLocker radial UI redesign source

The Rust radial-menu renderer in `src/ui.rs` has been updated with:
- a larger 460px wheel;
- a refined layered outer rim and centre hub;
- per-sector radial shading;
- colour-preserving muted states for unavailable actions;
- clearer sector separators;
- improved icon and label placement;
- a smaller centre hit-exclusion zone.

The existing `dist/ChanduLocker.exe` is retained only as the previous build and does NOT contain these source changes.

Build the updated executable on Windows before installing:

```powershell
powershell -ExecutionPolicy Bypass -File .\\BUILD.ps1
```

Then install the rebuilt package using the existing `INSTALL.ps1`. The Windows MSIX and shell DLL are unchanged by this UI-only source update.
