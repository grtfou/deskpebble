# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-21 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Phase 7 (multi-day events, yearly events, event overview; approved by the user on 2026-12-20) is written and was checked by the AI in a test copy of the app (plan appendix K). Merged into `main` on 2026-12-20 (https://github.com/grtfou/deskpebble/pull/4). The user tried it on macOS and found no problems. **Not tried on Windows yet.**
- Tests pass on macOS (2026-12-21): 53 Rust (`cargo test`), 37 frontend (`npm test`).
- Phase 8 (success toast) is written and checked by the AI in a test copy (plan appendix L); in a pull request, waiting for the user's check.
- macOS: everything confirmed by the user in the real app, and the 24-hour runs pass (plan appendix G).
- Windows 10 (phase 5): the user built `main` with no code changes and found everything in plan appendix B working; memory measured with `measure-mem.ps1` is below 250 MB (2026-12-18, plan appendix H). **v1 is done.**
- The phase 7 build is installed in `/Applications/DeskPebble.app` and running since 2026-12-20 17:21; the old copy is in the Trash. Calendar + 1 note after the start: 50.6 MB, 5 processes. Real data: the calendar at 190 × 180, one note; `events.json` is now version 3.

## Done this round

Phase 8: success toast (approved by the user on 2026-12-21; plan "Phase 8", results in plan appendix L). At the user's request the toast is in the middle of the editor or overview window, not of the screen. Reviewed (one fix: the fallback timer now counts from when the toast shows), committed on `feature/success-toast`, pull request opened.
- `src-tauri/src/popups.rs`: the popup state holds a hover popup or a toast (`PopupContent`, one row of show numbers); `show_toast` centers it on the calling window (the editor or the overview; changed from the screen's middle at the user's request); `toast_done` hides it after the page's fade, with a fallback 3 s after it shows; `hide_hover` (calendar, editor) leaves a toast alone, `hide_popup` ("Hide all") hides both.
- `src-tauri/src/commands.rs`: `save_event` and `delete_event` are `async` and show 「已新增事件」 / 「已儲存變更」 / 「已刪除事件」 after saving; new `toast_done`. `main.rs`, `window_manager.rs`: wiring.
- `src/tooltip/` (toast box, SVG check mark, 1.5 s CSS fade; page event `popup-show`), `src/shared/api.ts`.
- Documents: plan (phase 8, appendix B item, appendix L), project.md, user guide.

## Blockers / known issues

- **Windows: hang on the first launch after installing (reported 2026-12-21, cause not found).** Every time a new build is installed, the first launch hangs as soon as a date is clicked (the editor never opens; the taskbar shows DeskPebble "沒有回應" (Not responding)); after quitting and starting again, everything works. Not a synchronous-command deadlock: `open_editor` is already `async`. Leads: the editor is the first WebView2 window built after startup; the old copy is killed by the installer, so its WebView2 processes (same data folder) may still be shutting down when the new copy starts; our desk windows are owned by Explorer's desktop window, which ties our input queue to Explorer's; `set_focus` on Windows calls `SetForegroundWindow` (with a simulated Alt key). The user started that copy with the installer's last-page box "執行 DeskPebble" (Run DeskPebble); not known yet whether a copy started by hand also hangs. What Tauri's NSIS installer does (read 2026-12-21 in `installer.nsi`, `includes/process.nsh` and nsis-tauri-utils `nsis-process/src/lib.rs`): before installing it closes the running copy with the Restart Manager (`RmShutdown` with `RmForceShutdown`), so the old copy is force-killed, not quit; the last-page box calls `RunAsUser`, which, from a non-elevated installer, is a plain `ShellExecuteW` from the (32-bit) installer process, with no waiting. No code changed yet; the plan waits for the user's two tests (see Next Steps).
- Once `events.json` is version 3 (after the first event change in a phase 7 build), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- AI tools cannot drive native menus in the background; such checks are the user's. With the user's OK for full-screen control, the calendar's right-click menu can be checked in a test copy started with `--spike-normal-level` (on the desktop layer, a click counts as Finder's). A test copy with its own identifier runs beside the user's DeskPebble: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`, started with `--data-dir=<folder>`.
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Phase 8: the user checks the toast.** On branch `feature/success-toast`, in a pull request to `main` (not merged). The user checks in the real app what the AI could not (plan appendix L, "For you to confirm"): the look, deleting from the overview, hovering during a toast; then on Windows (appendix B). Fixes to the look go in `src/tooltip/tooltip.css`; the place in `centered` in `src-tauri/src/popups.rs`. Merge once the user is happy.
2. **Windows hang after installing (see known issues).** The user runs two tests on Windows: (A) quit DeskPebble from the tray menu first, then install with the last-page box ticked; (B) install with the box unticked, wait a minute, start it from the Start menu. A hangs, B fine → the installer's launch; A fine → the force-kill (WebView2 data folder or leftover WebView2 processes). Also the tail of `deskpebble.log`. Then, with the user's OK, add timed step logs around window creation in `src-tauri/src/popups.rs` (`open_editor`) for a Windows build.
3. **Phase 7 on Windows.** The user pulls `main` and builds it on the Windows 10 PC (docs/windows-build.md), then checks the calendar part of plan appendix B; layout problems of the date fields would be in `src/editor/editor.css`.
4. **Next feature.** The user picks it (v2 candidates: monthly and weekly recurring events, reminders, `.ics` import/export); discuss and write the plan in docs/implementation-plan.md before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
