# Validation

The five native targets passed the test, lint, and release build jobs on main at `cf01689`. [Five-platform CI](https://github.com/MDfox-ChaosZone/Font-Converter/actions/runs/43711909593)

## Automated checks (Windows x64, 2026-11-16)

- GPUI 0.3.13: the optimized desktop and CLI builds passed. Python 3.15.2 packaged the Windows x64 binaries. All package checksums matched, the desktop executable created its main window and closed normally, and the CLI extracted from the ZIP produced the expected JSON dry-run report.
- `cargo test --locked --workspace`: 20 tests pass (8 desktop/settings, 3 CLI integration, 9 engine integration). A directory-symlink traversal test runs only on Unix.
- `cargo fmt --all -- --check` and `cargo clippy --locked --workspace --all-targets -- -D warnings`: pass.
- Engine: the pinned Abel TTF and Source Code Pro OTF fixtures round-trip through WOFF2 with the correct TTF/OTF output choice. Glyph advances, bounds and outline commands, character mappings, units per em, glyph counts and name tables all match. This checks font semantics on these fixtures; it does not check byte equality or compatibility with every font.
- Engine edge cases: output collisions, outputs replacing inputs, existing-output policies, Unicode and nested paths, duplicate inputs, missing, malformed and oversized inputs, blocked output directories, atomic cleanup on failure, and cancellation.
- Desktop (headless GPUI): 10,000 rows render lazily and keyboard selection works (Down, End). Also covered: stale batch events are ignored, controls lock during conversion, a failed worker releases the UI, removing rows keeps ids aligned, platform file drops dispatch, and settings recover from invalid or incomplete settings. These are headless tests, not real GPU or OS drag-and-drop runs.

- Desktop (native Windows release window): six queued fonts produced four conversions, one existing-output skip and one read failure after a source was removed. A separate fourteen-file batch accepted cancellation from the footer and left later inputs unwritten. The size column moved into the filename subtitle when settings were opened in a narrow window. Native window input also exercised the conversion mode and parallel-task controls.

- Full-width queue (Windows x64): the footer opened and closed the settings panel. With it closed, clicking the folder name opened the native directory picker. Selecting a test folder redirected all three successful outputs there. One removed input produced a failure; selecting the failure count showed just that file, and Show all restored the other rows. A GPUI regression test checks keyboard selection and removal in the filtered view.

- Footer redesign (Windows x64, 2026-11-17): native clicks exercised all three appearance modes, both languages, opening and closing settings, choosing and resetting the output folder, and selecting overwrite from the queue menu. Three converted fonts were written to the chosen folder. The controls were also inspected at narrow window width.

Still unverified on Windows: native OS drag-and-drop onto the window, a real-mouse scrollbar drag, high-DPI changes, screen-reader output, keyboard focus order throughout the settings panel, and the close-while-converting prompt.

The WebAssembly build used GPUI 0.3.13 and WASI SDK 34.0 with the two top-level codec submodules. Chromium 159 and Firefox 159 opened the site under a local HTTP subdirectory, recovered after an invalid font, and converted both the TTF and OTF fixtures to WOFF2 and back. The decoded character maps, glyph order, and horizontal metrics matched the inputs.

## Packaged GPUI application (2026-11-15)

GitHub-hosted Ubuntu 24.04 x64 and macOS 15 Apple Silicon runners built the same pure GPUI 0.3.12 release snapshot (`d240ede63ea3862f3b3cd3c58e532ac584bbe78d`). All 20 workspace tests passed on each OS. SHA-256 checks passed both on the runners and on the downloaded artifacts. [Build and package run](https://github.com/MDfox-ChaosZone/Font-Converter/actions/runs/43695088914)

| Check | Ubuntu x64 (X11) | macOS Apple Silicon |
|---|---|---|
| Packages | DEB, RPM, AppImage and CLI archive produced. DEB installed and launched. RPM metadata and AppImage extraction checked. | DMG verified and mounted. The app copied from the volume launched. Both it and the app extracted from ZIP passed strict ad hoc signature verification. |
| Native file drop | A GTK source delivered six file URLs over X11 to the empty GPUI window. | An AppKit dragging session delivered six file URLs to the empty GPUI window and reported a copy operation. |
| Mixed batch | All six dropped TTF/OTF inputs converted. A separate launch with a fixture folder also converted all six. | All six dropped TTF/OTF inputs converted. A separate launch with a fixture folder also converted all six. |
| GUI cancellation | Clicked Cancel after output began. 8 of 512 files completed. | Clicked Cancel after output began. 6 of 512 files completed. |
| Packaged CLI | Six mixed inputs converted. SIGINT exited 130 with 6 completed and 506 cancelled. | Six mixed inputs converted. SIGINT exited 130 with 6 completed and 506 cancelled. |

The native GUI tests used real packaged executables and OS pointer events on hosted desktops. They verified the WOFF2 magic and declared byte length of every output in the six-file batch. After cancellation the process stayed alive and output counts stayed constant during a further four-second observation. Counts depend on timing. [Packaged interaction logs](https://github.com/MDfox-ChaosZone/Font-Converter/actions/runs/43695789647)

The extracted AppImage also passed under native Wayland on Ubuntu x64. With Xwayland disabled in a nested Sway session, a separate GTK application dragged six file URLs to the GPUI window. All six converted to WOFF2, as did the separate six-file folder batch. Clicking Cancel after output began left 8 of 512 outputs, with the count stable for four more seconds and the app still running. [Wayland interaction logs](https://github.com/MDfox-ChaosZone/Font-Converter/actions/runs/43695883557)

## Platform and release boundaries

CI and the draft-release workflow cover Windows x64/ARM64, Linux x64/ARM64 and macOS Apple Silicon. The November 15 validation covers Ubuntu x64 and macOS Apple Silicon on hosted runners. GUI interactions on Linux ARM64 and Windows ARM64, RPM installation on a Fedora-family system and macOS Gatekeeper behavior for a quarantined public download remain unverified for this snapshot. Linux packages rely on system libraries and GPU drivers. macOS uses ad hoc signing unless signing and notarization credentials are configured. Windows packages are unsigned.
