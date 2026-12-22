# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-22 14:47 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Phase 7 (multi-day events, yearly events, event overview; approved by the user on 2026-12-20) is written and was checked by the AI in a test copy of the app (plan appendix K). Merged into `main` on 2026-12-20 (https://github.com/grtfou/deskpebble/pull/4). The user tried it on macOS and found no problems. **Not tried on Windows yet.**
- Tests pass on macOS (2026-12-22): 59 Rust (`cargo test`), 42 frontend (`npm test`).
- The fix for the Windows hang after installing (`--quit`, `windows/hooks.nsh`, `stall.rs`; plan section 7) and the second code review (plan appendix M) are merged into `main` on 2026-12-22 (d9480ee, https://github.com/grtfou/deskpebble/pull/7, which includes pull request 6). The user tried the macOS items in the installed app and found no problems. **Not built or tried on Windows.**
- Phase 8 (success toast) is merged into `main` on 2026-12-21 (https://github.com/grtfou/deskpebble/pull/5). The user tried it in the test copy on macOS and found no problems. **Not tried on Windows yet.**
- macOS: everything confirmed by the user in the real app, and the 24-hour runs pass (plan appendix G).
- Windows 10 (phase 5): the user built `main` with no code changes and found everything in plan appendix B working; memory measured with `measure-mem.ps1` is below 250 MB (2026-12-18, plan appendix H). **v1 is done.**
- The build of bc64e38 (same content as `main` at d9480ee) is installed in `/Applications/DeskPebble.app` and running since 2026-12-22 13:43; the phase 8 copy is in the Trash. Calendar + 1 note after the start: 53.6 MB, 5 processes, CPU about 0.03%; the data files did not change. Real data: the calendar at 190 × 180, one note; `events.json` is version 3.

## Done this round

"About" in the tray icon's menu, and version 0.5.0 (both asked for by the user; plan section 7, "About" in the tray menu). **On branch `feature/about-menu`, not merged into `main` yet.**
- `src-tauri/src/tray.rs`: `build_menu(app, with_about)` adds `tray:about` above "開機時啟動" (Start at login) for the tray icon only, not for the calendar's right-click menu. `show_about` shows the name, the version (from `tauri.conf.json`) and the build date, on its own thread; one at a time.
- `src-tauri/src/desktop/` (`show_info`, in `macos.rs` and `win.rs`): the system dialog with DeskPebble's own icon; the dialog plugin only has the system's icons. `win.rs` passes a type check on the Mac (see Environment notes); **not built or tried on Windows.**
- `src-tauri/build.rs`: stores the time of the build (`DESKPEBBLE_BUILD_TIME`); it runs again when `dist/` changes, so on every `tauri build`. `src-tauri/src/model.rs`: `build_date()` turns it into a date in Taiwan time.
- Version 0.5.0 in `package.json`, `Cargo.toml`, `tauri.conf.json`, both lock files, and the installer's file name in the Windows guides.

## Blockers / known issues

- **Windows: hang on the first launch after installing (reported 2026-12-21; exact mechanism not known; a fix is written, not tried on Windows).** Installing a new build over a running copy and starting it with the installer's last-page box "執行 DeskPebble" (Run DeskPebble): the first click on a date hangs the app; after a restart all is well.
  - The user's tests (reported 2026-12-22), neither hangs: (A) quit from the tray menu first, then install and start with the box; (B) install over the running copy, box unticked, wait a minute, start from the Start menu. So the installer's launch alone is not the cause (A), nor is the way the old copy ends alone (B); it seems to take both the old copy being closed by the installer and an early start. B changed two things (wait and launch method), so which one matters is open. Unproven best guess: WebView2 processes left over from the old copy, in the same data folder.
  - How the installer closes the old copy (Tauri CLI 2.13.1 `process.nsh`, tao 0.38.0 `event_loop.rs`): Restart Manager → `WM_ENDSESSION` → tao calls `std::process::exit(0)` at once. Our `quit` (`tray.rs`) does not run, so notes are not asked to save the last half second of typing either.
  - `open_editor` is already `async`, so it is not the synchronous-command deadlock.
- The review found two ways windows could be built or changed in the middle of each other on Windows (`building()`, `on_foreground`). Both are fixed; whether either has to do with the hang above is not known.
- Once `events.json` is version 3 (after the first event change in a phase 7 build), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- AI tools cannot drive native menus in the background; such checks are the user's. With the user's OK for full-screen control, the calendar's right-click menu can be checked in a test copy started with `--spike-normal-level` (on the desktop layer, a click counts as Finder's). A test copy with its own identifier runs beside the user's DeskPebble: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`, started with `--data-dir=<folder>`.
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Merge "About" and version 0.5.0** (branch `feature/about-menu`): push it and open a pull request when the user says so. The user confirmed the menus, the dialog and its icon on macOS (2026-12-22, test copy). `/Applications` still has the build without "About"; install a new one only if the user asks. On Windows, `show_info` in `src-tauri/src/desktop/win.rs` is still to be tried (plan appendix B).
2. **Try the fix for the Windows hang.** The user builds it on Windows (`main`), quits the old copy from the menu, installs; then installs over the running new copy three times, with the last-page box ticked, clicking a date each time. The first install goes from 0.1.0 to 0.5.0: choose "Do not uninstall" on the page about the older version (docs/windows-build.md). If the installer does not build, open `src-tauri/windows/hooks.nsh`; if it still hangs, look for "not done after 5 s" in `deskpebble.log` and open `src-tauri/src/popups.rs` at that step. Then the Windows items of plan appendix M (Win+D, no maximizing; `src-tauri/src/desktop/win.rs`).
3. **Phases 7 and 8 on Windows.** With the same build (docs/windows-build.md), the user checks the calendar part of plan appendix B, the toast included; layout problems of the date fields would be in `src/editor/editor.css`, of the toast in `src/tooltip/tooltip.css`.
4. **Next feature.** The user picks it (v2 candidates: monthly and weekly recurring events, reminders, `.ics` import/export); discuss and write the plan in docs/implementation-plan.md before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
- The Windows code can be type-checked here (about 3 min; not a build): in `src-tauri`, `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<folder outside the repo> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`, with a stand-in `llvm-rc` on `PATH` that only creates the file named after `/fo`.
