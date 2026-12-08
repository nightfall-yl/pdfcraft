# PdfCraft app icon

<img src="hicolor/256x256/apps/ai.storyteller.pdfcraft.png" alt="PdfCraft app icon: a red PDF tile" width="128">

**Artwork:** a red rounded tile with a white PDF mark. The project owner supplied it as
`PE_OS26_icon.icns` (2026-12-05); `pdfcraft-master.icns` is that file, and every other app icon
below is generated from its largest PNG representation.

The master's largest representation is 256 px, so the 512 and 1024 px outputs are upscaled. The
artwork already carries a transparent margin, and the same rendering is used on every platform.

**Provenance:** the project owner's original artwork, made for PdfCraft (no third-party material).
Licence: [LICENSE.txt](LICENSE.txt) (`MIT OR Apache-2.0`, like the repo).

## Files

| File | What it is |
|---|---|
| `pdfcraft-master.icns` | the supplied master (256 px maximum); read by the generator, never written |
| `pdfcraft-1024.png` | 1024 px; also the runtime Dock icon on macOS |
| `pdfcraft.icns` | macOS icon (16–1024 px), rebuilt from the master |
| `pdfcraft.ico` | Windows icon (16–256 px), embedded in `pdfcraft.exe` by `apps/pdfcraft/build.rs` |
| `pdfcraft-document.svg` | Windows PDF file icon master: a Lucide document outline, red badge and outlined PDF lettering; no font dependency |
| `pdfcraft-document.ico` | Windows PDF file icon (16–256 px), embedded as resource 2 in `pdfcraft.exe` |
| `hicolor/<n>x<n>/apps/ai.storyteller.pdfcraft.png` | Linux hicolor theme, 16–512 px; the 256 px one is the runtime icon on Windows and Linux |
| `apps/pdfcraft-web/favicon.ico` | Browser tab icon for the web build (16, 32 and 48 px) |
| `pdfcraft.svg` | previous vector artwork, retained only as the macOS DMG background source (`packaging/macos/dmg/background.svg`) |

There is no `hicolor/scalable` icon: the master is raster, so every size is a generated PNG.

Where it shows: `apps/pdfcraft/src/main.rs` sets the window icon (Dock, taskbar, Alt-Tab, launcher)
and the Wayland app id `ai.storyteller.pdfcraft`; `packaging/linux/ai.storyteller.pdfcraft.desktop`
names the hicolor icon; `apps/pdfcraft-web/index.html` loads the web favicon.

Windows PDF files use resource 2 (`"pdfcraft.exe",-2`) when PdfCraft is chosen as the default
reader; the app keeps resource 1. The document outline is adapted from Lucide `file-text`
1.49.0 (ISC); its badge and outlined lettering are original (`MIT OR Apache-2.0`), covered by
[LICENSE-document.txt](LICENSE-document.txt). Both icons are embedded, requiring no runtime
sidecar. This provides a file type icon; first-page thumbnails still need a thumbnail provider.

## Regenerate

```sh
packaging/icons.sh        # macOS: sips, iconutil and python3; resvg for the document icon
cargo xtask assets --write  # after updating the sha256 values in ATTRIBUTION.toml
```
