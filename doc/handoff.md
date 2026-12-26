# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-26 14:32 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Phase 7 (multi-day events, yearly events, event overview; approved by the user on 2026-12-20) is written and was checked by the AI in a test copy of the app (plan appendix K). Merged into `main` on 2026-12-20 (https://github.com/grtfou/deskpebble/pull/4). The user tried it on macOS and found no problems. **Not tried on Windows yet.**
- Tests pass on macOS (2026-12-26): 79 Rust (`cargo test`; 2 more run by hand), 46 frontend (`npm test`).
- The fix for the Windows hang after installing (`--quit`, `windows/hooks.nsh`, `stall.rs`; plan section 7) and the second code review (plan appendix M) are merged into `main` on 2026-12-22 (d9480ee, https://github.com/grtfou/deskpebble/pull/7, which includes pull request 6). The user tried the macOS items in the installed app and found no problems. **Not built or tried on Windows.**
- Phase 8 (success toast) is merged into `main` on 2026-12-21 (https://github.com/grtfou/deskpebble/pull/5). The user tried it in the test copy on macOS and found no problems. **Not tried on Windows yet.**
- "About" in the tray menu and version 0.5.0 are merged into `main` on 2026-12-22 (998c679, https://github.com/grtfou/deskpebble/pull/8). The user confirmed them on macOS. **Not built or tried on Windows.**
- Phase 9 (public holidays of Taiwan and Japan; approved by the user on 2026-12-26) is written, checked by the AI, and tried by the user on macOS without problems (plan appendix N). It is committed on the branch `feature/public-holidays`, together with the Windows documents of 2026-12-22. The AI tested the dialog after a failed update, at the user's request. **Not pushed, no pull request. Not tried on Windows** (type-checked only)**.**
- macOS: everything confirmed by the user in the real app, and the 24-hour runs pass (plan appendix G).
- Windows 10 (phase 5): the user built `main` with no code changes and found everything in plan appendix B working; memory measured with `measure-mem.ps1` is below 250 MB (2026-12-18, plan appendix H). **v1 is done.**
- Version 0.5.0 (built from `main` at 998c679) is installed in `/Applications/DeskPebble.app` and running since 2026-12-22 14:54; version 0.1.0 is in the Trash. Calendar + 1 note right after the start: 61.6 MB, 5 processes, CPU about 0.05%; the data files did not change. Real data: the calendar at 190 × 180, one note; `events.json` is version 3.

## Done this round

**Phase 9, public holidays of Taiwan and Japan (2026-12-26): built, tried by the user on macOS, committed on `feature/public-holidays`.** Design in plan section 7, results in appendix N.
- `src-tauri/src/holidays/` (new): `rules.rs` works out the holidays of 2026–2050 from the law; `source.rs` is the only code that goes online (system `curl`, three government sites) and refuses anything unexpected; `mod.rs` chooses the data for each year, updates by itself in November and December (used only when two fetches on different days agree), and runs "立即更新" (Update now). `data/`: the official files, as published.
- When "立即更新" fails, a system dialog says for each country why (no connection, or the government's data changed and DeskPebble needs a new version). The user asked for this. Failed automatic updates only go to the log.
- `tray.rs`: submenu "國定假日". `state.rs`, `model.rs`: `holidays.json` and the switches in `settings.json`. `commands.rs`: `list_holidays`, `day_started`. `popups.rs`: the popup also shows on a day with only a holiday.
- `src/shared/holidays.ts` (new), `src/calendar/`, `src/tooltip/`: the lines, the red number, the names. `src/tooltip/main.ts` now waits for its styles before it measures the popup.
- New crate `encoding_rs`. Documents: plan, `doc/project.md`, `docs/guide/using.md`.

**The round before (2026-12-22): Windows without installing.** The user chose to use `deskpebble.exe` alone, with the data still in `%APPDATA%` (plan section 2). Documents only, no code change; **the steps are not tried on Windows.**
- `docs/guide/build-windows.md`: new section "Use DeskPebble without installing" (build with `--no-bundle`, copy to `C:\DeskPebble`, what to watch out for, switching from the installed version, removing), its own update steps, and one more row in the problem table.
- `docs/windows-build.md` (section 3), `docs/guide/using.md` (sections 1, 9, 11), `README.md`, `doc/project.md`: the short version. `using.md` said the data folder may not exist after the first launch; it does (`Store::open` creates it), so that is corrected.
- Checked in the code: the C++ runtime and the WebView2 loader are built into the exe, so one file is enough; the WebView2 Runtime itself must be on the computer.

## Blockers / known issues

- **Windows: hang on the first launch after installing (reported 2026-12-21; exact mechanism not known; a fix is written, not tried on Windows).** Installing a new build over a running copy and starting it with the installer's last-page box "執行 DeskPebble" (Run DeskPebble): the first click on a date hangs the app; after a restart all is well.
  - The user's tests (reported 2026-12-22), neither hangs: (A) quit from the tray menu first, then install and start with the box; (B) install over the running copy, box unticked, wait a minute, start from the Start menu. So the installer's launch alone is not the cause (A), nor is the way the old copy ends alone (B); it seems to take both the old copy being closed by the installer and an early start. B changed two things (wait and launch method), so which one matters is open. Unproven best guess: WebView2 processes left over from the old copy, in the same data folder.
  - How the installer closes the old copy (Tauri CLI 2.13.1 `process.nsh`, tao 0.38.0 `event_loop.rs`): Restart Manager → `WM_ENDSESSION` → tao calls `std::process::exit(0)` at once. Our `quit` (`tray.rs`) does not run, so notes are not asked to save the last half second of typing either.
  - `open_editor` is already `async`, so it is not the synchronous-command deadlock.
- The review found two ways windows could be built or changed in the middle of each other on Windows (`building()`, `on_foreground`). Both are fixed; whether either has to do with the hang above is not known.
- Once `events.json` is version 3 (after the first event change in a phase 7 build), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- AI tools cannot drive native menus in the background; such checks are the user's. With the user's OK for full-screen control, the calendar's right-click menu can be checked in a test copy started with `--spike-normal-level` (on the desktop layer, a click counts as Finder's). A test copy with its own identifier runs beside the user's DeskPebble: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`, started with `--data-dir=<folder>`.
- On 2026-12-26 the computer-use tool did not find a newly built test copy, and the shell may not record the screen, so the AI could not take pictures of the app. The built pages were drawn with a small WebKit program instead (plan appendix N).
- Open question to the user (asked on 2026-12-26, not answered): should a dialog also appear when the automatic updates have not succeeded by the end of December? Today such failures only go to the log. The AI recommends it. If yes: write it in the plan first, then `day_started` and `update` in `src-tauri/src/holidays/mod.rs`.
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Phase 9: push `feature/public-holidays` and open a pull request**, when the user says so (nothing is left to check on macOS; plan appendix N). After the merge, install into `/Applications` only if the user asks. For an update that must fail, start a test copy with `open -n --env https_proxy=http://127.0.0.1:9 <app> --args --data-dir=<folder>`; the code is `update` and `failure_text` in `src-tauri/src/holidays/mod.rs`.
2. **The no-install build on Windows, with phases 7, 8 and 9 and "About".** Open docs/guide/build-windows.md, "Use DeskPebble without installing": the user follows it on the Windows PC; correct the steps where they differ. With that build, the user checks the calendar part of plan appendix B, the toast and "About" (menu, dialog, icon; `show_info` in `src-tauri/src/desktop/win.rs`) included; layout problems of the date fields would be in `src/editor/editor.css`, of the toast in `src/tooltip/tooltip.css`.
3. **Try the fix for the Windows hang** (only matters when the installer is used). The user builds it on Windows (`main`), quits the old copy from the menu, installs; then installs over the running new copy three times, with the last-page box ticked, clicking a date each time. The first install goes from 0.1.0 to 0.5.0: choose "Do not uninstall" on the page about the older version (docs/windows-build.md). If the installer does not build, open `src-tauri/windows/hooks.nsh`; if it still hangs, look for "not done after 5 s" in `deskpebble.log` and open `src-tauri/src/popups.rs` at that step. Then the Windows items of plan appendix M (Win+D, no maximizing; `src-tauri/src/desktop/win.rs`).
4. **Next feature.** The user picks it (v2 candidates: monthly and weekly recurring events, reminders, `.ics` import/export); discuss and write the plan in docs/implementation-plan.md before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
- The Windows code can be type-checked here (about 3 min; not a build): in `src-tauri`, `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<folder outside the repo> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`, with a stand-in `llvm-rc` on `PATH` that only creates the file named after `/fo`.
