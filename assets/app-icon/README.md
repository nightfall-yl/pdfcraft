# PdfCraft app icon

**Artwork:** an original dark blue-green document tile with a folded corner, abstract editable
page lines and a teal flowing path with amber control points. It is drawn as vector geometry in
`pdfcraft.svg`; no third-party artwork, lettering, typeface or embedded raster image is used.

**Provenance:** original work created for PdfCraft in this repository. Licence: [LICENSE.txt](LICENSE.txt)
(`MIT OR Apache-2.0`).

## Files

| File | What it is |
|---|---|
| `pdfcraft.svg` | App icon master for macOS, Windows and Linux |
| `pdfcraft-master.png` | Legacy raster source retained for history; not used to generate current icons |
| `pdfcraft-1024.png` | 1024 px macOS grid icon; also the runtime Dock icon |
| `pdfcraft.icns` | macOS icon |
| `pdfcraft-document.icns` | Legacy document icon retained for history |
| `pdfcraft.ico` | Windows app icon, embedded in `pdfcraft.exe` |
| `hicolor/<n>x<n>/apps/ai.storyteller.pdfcraft.png` | Linux hicolor theme; the 256 px one is the runtime icon on Windows and Linux |
| `hicolor/scalable/apps/ai.storyteller.pdfcraft.svg` | Linux scalable icon |
| `pdfcraft-document.svg` | Original PDF file icon master |
| `pdfcraft-document.ico` | Windows PDF file icon, embedded as resource 2 |
| `apps/pdfcraft-web/favicon.ico` | Browser tab icon for the web build |

The app icon is used by the window, Dock, taskbar, Alt-Tab, launcher and app bundle. Windows PDF
files use resource 2 (`"pdfcraft.exe",-2`) when PdfCraft is chosen as the default reader.

## Regenerate

```sh
packaging/icons.sh
cargo xtask assets --write
```
