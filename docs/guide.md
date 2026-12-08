# Sniplet guide

A Rust screenshot utility and editor for Windows, macOS, and Linux, built with
[Rune](https://github.com/anomalyco/rune). Capture a screen or area,
add annotations, then copy or save the image.

## Run

Clone the repository:

```sh
git clone https://github.com/m4tta/sniplet.git
cd sniplet
```

Install stable Rust and the native prerequisites below, then:

```sh
cargo run -p sniplet-app -- --demo
cargo run -p sniplet-app -- path/to/image.png
cargo run -p sniplet-app
```

Capture from the tray menu or use Ctrl/Cmd + Shift + 1 (screen), 2 (area),
3 (window), 4 (scrolling), 5 (repeat area), 6 (active window), or 7
(capture text/QR). Ctrl/Cmd + Shift + 8 reopens the editor. Closing the editor
keeps Sniplet in the tray when the desktop provides one. On macOS, it hides the
window and removes Sniplet from the Dock. Reopen Sniplet restores the same image.
Quit Sniplet or Ctrl/Cmd+Q exits.

The editor supports selection/crop, arrows, lines, text, rectangles, ovals,
freehand, counters, rulers, blur, pixelation, highlight, spotlight, erase,
magnifiers, backdrops, pasted images, and added captures. New magnifiers show a
source circle and a larger lens joined by a line. Move either circle with its
center handle; use its right-edge handle to change size. Press A for Arrow;
arrows start with a bold, smooth solid style. The arrow palette offers Solid,
Hand drawn, Thin, and Double ended styles, plus a tapered size slider (1–30).
Size changes preview live; one drag is one undo step. Drag the middle handle to bend an
arrow, or either endpoint to reposition it. Drag its shaft to move the whole
arrow. Draw, then select with V to move or resize other annotations.

Hold 1 or Left/Right to measure a width. Hold 2 or Up/Down to measure a height.
Move the pointer over an area or gap, then click to place the red ruler and label.
Hold Shift for outer edges. Use the wheel to adjust sensitivity. Click the image
size to switch between points and physical pixels. Release the key or press
Escape to clear the live preview. Selected objects keep their arrow-key controls.

Double-click text to edit it; Alt-drag to
duplicate. Enter crops a raster selection; Escape cancels. Copy/export uses
the selection when present. Undo/redo preserves editing operations.

Middle-drag or Space-drag pans. Ctrl/Cmd + wheel zooms at the pointer.
Ctrl/Cmd + 1 fits, 0 uses actual pixels, and 2 fits the selection. Z + click
zooms in (Alt zooms out). Tab copies the sampled color. The application menu
auto-adjusts a raster selection to visible content; Ctrl/Cmd-click selects a monotone region.
Capture text/QR copies the recognized content and opens a centered, closable
text area over the screenshot. You can edit the result and choose Copy text,
or close it with Escape. For any opened image, choose the OCR tool at the end
of the tool dock and drag over a region to recognize its text or QR code without
changing the image. Ctrl/Cmd + O recognizes the current selection. The
application menu also includes text recognition and QR decoding for the
current image or selection.

Save PNG/JPEG/WebP through the native save dialog. The main switch **Save
screenshots automatically** in Settings turns on automatic save into the
screenshots folder, with no dialog. Three options below it select the moments.
They work alone or together:

- **When you capture** saves each new capture. It is on when you turn on the main switch.
- **When you copy** also saves the image each time you copy it.
- **When you press Ctrl/Cmd + S** saves to the folder instead of opening the save dialog.

With the main switch on and all three options off, nothing saves, and the main switch says so.
With the main switch off, nothing saves automatically. The options keep their values.

Files are named like `Sniplet 2026-12-08 at 14.03.22.png`. Sniplet never
replaces an older file. One screenshot makes one file: a copy or save of the same
image writes that file again, so it has your latest edits. A copy or save of a
selection makes its own new file, and the file of the full screenshot does not change. Images you open from
disk are not saved on capture. A failed automatic save shows an error and does not
stop the copy. With the main switch or **When you press Ctrl/Cmd + S** off, Ctrl/Cmd + S opens the save dialog.
Ctrl/Cmd + Shift + S saves an editable `.sniplet` project and its `.source.png` companion; keep them together.
Existing `.clippy` projects also open in Sniplet.
The application ID and preferences namespace are `io.github.m4tta.sniplet`.
Drag the dotted file button, labeled `Drag'n'Drop Image`, into Finder or another
application to export a PNG. It includes the current edits, or the selected area
when a raster selection is active. The button is disabled until an image is open.
Pin creates a movable floating image; wheel resizes it, its hover controls change
opacity or return it to the editor, and Escape/right-click closes it. Add Capture
places a new capture to the right on an expanded canvas as an editable object.

## Native prerequisites

- **Windows:** Visual Studio 2022 Build Tools with Desktop development with C++;
  a graphics driver supporting Direct3D. Windows OCR is used when available.
- **macOS:** Xcode with the macOS SDK and Metal toolchain; Screen Recording permission for capture.
  OCR uses the Vision framework included with macOS, so it needs no install.
- **Linux:** Vulkan-capable graphics and X11 or Wayland. On Ubuntu/Debian install
  `build-essential clang cmake pkg-config libxcb1-dev libxkbcommon-dev
  libxkbcommon-x11-dev libwayland-dev libvulkan-dev libfontconfig1-dev
  libasound2-dev libssl-dev libx11-dev libxrandr-dev libdbus-1-dev
  libgbm-dev libegl-dev libpipewire-0.3-dev libclang-dev libwebkit2gtk-4.1-dev`.
  Install `tesseract-ocr` for text recognition. Capture support depends on
  the desktop/compositor; see the platform testing notes.

## Upload and preferences

Open the application menu → Settings, press `Ctrl/Cmd + ,`, or start with
`sniplet --settings`. Settings open in a separate window with General, Capture,
Shortcuts, and Save & Share tabs at the top. Every change saves when you make it,
and a short "Saved" message confirms it. Errors show next to the setting. The
upload destination is the one exception: it saves when you select **Save
destination**, because its fields are checked together.
General includes appearance, **Launch at startup**, keeping the editor on top,
and updates. Capture includes the window screenshot background, automatic
clipboard copy, hiding the editor after export, and the scrolling frame limit
and speed. Save & Share includes the screenshots folder, the automatic save
switch and its three options, image format, 1× saving for Retina captures, and the upload destination. Saving at 1× keeps the
editable capture and clipboard at full resolution.
Turn on Launch at startup to start Sniplet in the tray when you sign in.
The editor stays closed until you use a capture shortcut or open it from the tray.
Turn the switch off to remove startup registration. A manual launch opens the editor.
You can also use `sniplet --minimized` to start in the tray. An image, project,
`--demo`, or `--settings` takes priority and opens a window. If the tray is
unavailable, Sniplet opens the editor so that you can still use the app.
Windows uses the current user's Run registry entry. Linux uses an XDG autostart
entry. macOS uses Login Items and requires a packaged app; the system can ask
you to approve it. Keep the app in a fixed location after you enable startup.
In Shortcuts, click a shortcut and press the new keys. Esc cancels, and Backspace
turns the shortcut off. Global shortcuts pause while a shortcut field records, and a
combination that another shortcut uses is refused. Changes apply immediately. The macOS menu bar also offers
upward scrolling capture under More. Upload is disabled until a destination is configured.
Capture → Window screenshot background offers Wallpaper, Transparent, Solid color,
and Trim shadow. Padded modes add a soft shadow and 0–120 points of padding
(32 by default), scaled for the capture's display. Choose a preset color or a hex color,
use the desktop wallpaper, or choose an image. Wallpaper images are center-cropped
to fill the frame. If the wallpaper cannot be read, Sniplet uses the chosen solid
color and reports this in the editor. Trim shadow keeps the exact native window
bounds. These settings apply to both selected-window and active-window captures;
area, screen, and scrolling captures keep their existing behavior. PNG and WebP
preserve transparent padding; JPEG uses the existing opaque export behavior.
Sniplet follows the system's light or dark appearance by default. Settings →
General → Appearance lets you choose System, Light, or Dark; changes apply immediately and
remain selected after restarting.
Capture Window (`Ctrl/Cmd + Shift + 3` by default) shows the desktop with a capture
cursor and camera marker. Windows and Linux hide the editor; macOS also allows
capturing the editor itself. Point at a visible window to highlight it, then click
to capture it. Escape or right-click cancels
without reopening the editor.
Settings → Save & Share → Upload accepts a signed PUT URL and an optional public
image URL, or an S3-compatible destination. For S3, the page shows whether the
AWS credentials are set in the environment. Use the application menu → Upload image to
upload the current image and copy its link. Saving a destination makes no network request.

S3-compatible uploads can also be configured in the settings file:

```json
{
  "cloud_upload": {
    "type": "s3",
    "bucket": "screenshots",
    "region": "us-west-2",
    "endpoint": null,
    "key_prefix": "sniplet",
    "public_base_url": "https://images.example.com"
  }
}
```

Merge this field into the existing settings. S3 credentials are read from
`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, and optional `AWS_SESSION_TOKEN`,
or else from the shared credentials file (`~/.aws/credentials`, profile
`AWS_PROFILE` or `default`); they are never written into settings. Without a public base URL, upload returns
a signed GET link valid for up to seven days.

## Package

Create a portable release on the current host:

```powershell
.\scripts\package.ps1
& .\dist\sniplet-x86_64-pc-windows-msvc\Sniplet.exe --demo
```

```sh
./scripts/package.sh
```

The shell script creates `dist/Sniplet.app` and `dist/Sniplet.dmg` on macOS,
or a portable Linux directory under `dist/`. On Mac, open the DMG and drag
Sniplet to its Applications shortcut. Eject the image, then open the installed
app. Debug packages use `Sniplet-debug.app` and `Sniplet-debug.dmg`.
Mac packaging also requires Python 3.11 or newer and `dmgbuild`, which sets
the disk image's Finder window. Install it with
`python3 -m pip install -r scripts/requirements-release.txt`.
Packages contain the executable, README, and licenses.
The app icon is included in the macOS bundle and Windows executable. Linux
packages include a desktop entry and icons under `share/icons/hicolor`; install
the `bin` and `share` contents into the matching directories in `~/.local` to
show Sniplet in your app launcher. The Windows system tray uses the same scissors
symbol as the macOS menu bar and changes color with the taskbar theme.

On macOS, the script uses a local signing certificate named `Sniplet Development`
if it is in your Keychain. Keep this certificate and its private key for later
builds so macOS can retain the app's capture permission. A local certificate does
not need an Apple developer account. If the certificate is absent, the script
uses ad hoc signing, which can require a new permission grant after a rebuild.
Set `SNIPLET_SIGNING_IDENTITY` to select a certificate name or SHA-1 fingerprint;
set it to `-` to use ad hoc signing. Keep private keys outside the repository.
Local signing is for development; it does not notarize a public release.

## GitHub releases

The **Release** workflow builds a nightly from `main` every few hours when
`main` has new commits. Run it by hand with channel **stable** to rebuild the
newest passing nightly as a stable release. Builds run in parallel for Mac Apple
Silicon, Mac Intel, Windows x64, and Linux x64. See
[the release instructions](releases.md) for versions, downloads, repeat runs,
and signing.

## Testing on a Mac

Install Xcode and select it as the active developer directory.

After installing Rust and the macOS prerequisites, run the automated checks and
create a debug app bundle for native testing:

```sh
rustup component add rustfmt clippy
bash scripts/verify.sh all
SNIPLET_PACKAGE_PROFILE=debug bash scripts/package.sh
open dist/Sniplet-debug.app
```

Sniplet asks for the Screen Recording permission when it starts. Allow Sniplet in
System Settings, then quit Sniplet and open it again. Test area capture with
Cmd+Shift+2, fullscreen capture with Cmd+Shift+1, and window capture with
Cmd+Shift+3. Escape should cancel either interactive capture and leave the
editor hidden; Cmd+Shift+8 reopens it. Press A in the editor to test arrows.

For the bounded startup and real capture diagnostics, run
`bash scripts/verify.sh all --native`. The native diagnostic writes results to
`artifacts/self-test`; the [platform testing guide](platform-testing.md)
lists the remaining manual checks. Generated captures, private settings,
build outputs, and local research downloads are excluded from Git.

## Verification

```powershell
.\scripts\verify.ps1
.\scripts\verify.ps1 -Native
```

```sh
./scripts/verify.sh
./scripts/verify.sh --native
```

On Windows, check the startup window states after a build:

```powershell
cargo build -p sniplet-app --locked
python scripts/test_startup.py target/debug/sniplet.exe
```

The check tests a minimized launch, a manual launch, and an explicit request
to open Settings. It stops only its own processes and does not change startup registration.

Generate a repeatable arrow rendering fixture for visual review:

```sh
cargo run -p sniplet-core --example arrow_gallery -- artifacts/arrow-gallery.png
```

Measure interactive rendering in an optimized build:

```sh
cargo run --release -p sniplet-core --example interactive_render_bench -- artifacts/interactive-performance/render-benchmark.csv
```

The benchmark covers arrow anchors, new-tool previews, and several annotations
at 1600×900, 2560×1440, and 3840×2160. Preview updates coalesce pointer events
into display frames, and replaced GPU images are released.
Pass an editable `.sniplet` project as the second argument to measure its actual
annotations; append `--project-only` to skip the synthetic workloads.

The scripts run formatting, strict linting, workspace tests, and headless Rune
pointer and keyboard tests of the real views. Native mode launches a smoke-test window and runs
a real capture-to-PNG self-test; its output is in `artifacts/self-test`.
Upload tests use a loopback HTTP server and never send screenshots externally.

## Known limitations

Sniplet implements the main capture, annotation, export, tray, hotkey, OCR/QR,
scrolling, pin, project, and upload paths. Several features are
still incomplete. Window presentation modes, cursor capture,
manual-scroll speed and idle feedback, advanced text/freehand/highlighter
styles, comparison GIF, print, upload history, contrast checking, URL-scheme
commands, and OS credential-store integration are not implemented.
Some tools still need more property controls. See the
[feature checklist](parity.md) for implementation and test status.

Platform qualification is a separate gap. Windows native capture, editor input,
and diagnostics have passed locally, while mixed-DPI hardware, tray/hotkey
lifecycle, cross-application clipboard behavior, and pin behavior still need
full desktop records. WSLg can open the editor through Wayland and X11, but its
capture backends are incompatible; physical Linux X11/Wayland desktops have not
been qualified. GitHub Actions builds and tests the workspace on all three
platforms. On an Apple Silicon Mac at commit `3fffbcf`, all 124 tests passed,
along with native screen/area capture, editor input, PNG export, clipboard paste
into Preview, and project save/reload. Window capture selected the wrong target,
and OCR was blocked by missing Tesseract. See the
[Mac test record](platform-testing.md#observed-macos-run-october-4-2026).
The Mac window picker now excludes system layers. Its Dock/Preview test, 25
platform tests, and 49 app tests pass. Final packaged Preview capture needs the
Screen Recording grant for the new app ID. See the
[window picker fix record](platform-testing.md#macos-window-picker-fix-october-4-2026).
The linked magnifier passed native Mac creation, circle movement, size changes,
factor adjustment, undo and PNG export. All 52 core and 50 app tests passed;
see the [magnifier test record](platform-testing.md#macos-linked-magnifier-october-4-2026).
Visual checks at 1× and 2× remain open.

## Feature coverage and testing

[The feature checklist](parity.md) tracks implementation and open checks.
[Platform testing](platform-testing.md) records test results and the checks
that still need native machines. Development is active, and full verification
on all three platforms remains open.

The bundled Noto Sans font is licensed under the SIL Open Font License;
see [`assets/fonts/OFL.txt`](../assets/fonts/OFL.txt).
