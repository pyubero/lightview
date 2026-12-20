# lightview — history

How lightview got from an idea to 1.0 (2026-10-28 to 2026-11-09). The full planning documents (`PROJECT_BRIEF.md`, `ROADMAP-v2/3/4.md`) are in git at tag `v1.0.0`; releases are in `CHANGELOG.md`.

## Aim and principles
- A fast, simple image viewer in Rust that becomes the default image app, first on Linux (Kubuntu, KDE Plasma), then Windows.
- A viewer with a good toolbox: not a gallery manager (no catalogue, albums, tags or thumbnail grid) and not Photoshop (no layers, brushes, RAW development or generative fill).
- **Fast:** window under 200 ms (P1a), image as fast as decoding allows with a preview first (P1b), next/previous in one frame (P2), the UI never waits on decoding (P3).
- **The original is safe:** edits always go to a copy; file actions (Rename, Delete to Trash, Group Duplicates) are asked for and undoable.
- **Mostly Rust:** C libraries (libjpeg-turbo, libheif, ONNX Runtime) are loaded at run time and optional.
- **Private and harmless:** no telemetry or background network use; neighbours are decoded unopened, so every decoder has limits and a malicious-file test.

## v1: the viewer (milestones 1–7)
- The original 100 ms target was missed: eframe takes 115–200 ms to the first frame and a 12 MP JPEG ~360–410 ms to decode. P1 was split into P1a and P1b, and egui kept, since decoding is the bottleneck.
- The EXIF thumbnail shows first, then libjpeg-turbo's reduced-size decode, then the sharp image (window 121 ms, preview 124 ms, full 243 ms on a 12 MP photo).
- Navigation, zoom/pan, fullscreen, menus, the `.desktop` file, rotate/flip, Settings, Save As and EXIF editing to a copy.

## v2: editing, AI and Windows (milestones 8–21)
- An undoable edit list (crop, resize, colour, rotate/flip, markup) applied to the full image only when saving; selections and clipboard; the inspector sidebar; markup and Measure.
- Local AI on request: ONNX Runtime downloaded, never bundled; every model pinned by SHA-256 with its licence shown first. Remove Background, Denoise (SCUNet), Enhance (BSRGAN 4×, DarkIR, Real-ESRGAN converted in `lightview-models`), NVIDIA GPUs via CUDA 12 (Pascal support).
- Translations by English-text keys; one code base for Windows, with releases built by GitHub Actions.
- Dropped: diffusion restorers (DiffBIR, HYPIR: gigabyte downloads, non-commercial parts, too slow on a 4 GB GPU); JPEG 2000 (no pure-Rust encoder).

## v3: closing the gaps with other viewers (milestones 23–34)
- Everyday basics (drag and drop on X11/Windows, Save Copy, Rename, reload on change), HEIC/AVIF/JPEG XL/RAW previews and more formats, ICC colour management on decode, Straighten, Red Eye, Pixelate, OCR and QR codes, accessibility, themes, custom shortcuts, more languages.
- Dropped: slideshow, print and wallpaper, compare two images, speed benchmarks against rivals, lossless JPEG transforms, more adjustments and markup stamps, Flathub/rpm/AppImage, macOS (no Mac to test on).

## v4: more local AI, Group Duplicates, rework (milestones 32, 35)
- WebGPU for AMD/Intel GPUs, Blur/Replace Background, Select Object (MobileSAM), Remove Object (LaMa, MI-GAN), the Local AI menu.
- Group Duplicates in Folder: pHash on a 1/8 decode, single-linkage groups moved into folders, undoable, nothing cached on disk.
- A code review found the architecture sound; facts written twice and hand-written resets were fixed (`App::enabled`, `Tool` variants, `Shown`) and big files split by concern, with no behaviour change.
- Dropped: Restore Faces (GFPGAN and CodeFormer contain non-commercial parts), colourising, image captions.

## 1.0 and after
- 1.0 declared lightview feature-complete and Windows supported; only bug fixes and translations follow.
- Never done, not planned: drag and drop on Wayland (waits for winit), WebP EXIF editing (blocked on `little_exif`), Windows code signing (SignPath once usage builds up), claiming the newer formats in set-as-default, sidecar files in Group Duplicates.
