# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-22 13:18 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Phase 7 (multi-day events, yearly events, event overview; approved by the user on 2026-12-20) is written and was checked by the AI in a test copy of the app (plan appendix K). Merged into `main` on 2026-12-20 (https://github.com/grtfou/deskpebble/pull/4). The user tried it on macOS and found no problems. **Not tried on Windows yet.**
- Tests pass on macOS (2026-12-22): 58 Rust (`cargo test`), 42 frontend (`npm test`).
- The fix for the Windows hang after installing (`--quit`, `windows/hooks.nsh`, `stall.rs`; plan section 7) is committed on `fix/windows-install-hang` (c06bcb9), in a pull request to `main`, not merged. **Not built or tried on Windows.**
- Phase 8 (success toast) is merged into `main` on 2026-12-21 (https://github.com/grtfou/deskpebble/pull/5). The user tried it in the test copy on macOS and found no problems. **Not tried on Windows yet.**
- macOS: everything confirmed by the user in the real app, and the 24-hour runs pass (plan appendix G).
- Windows 10 (phase 5): the user built `main` with no code changes and found everything in plan appendix B working; memory measured with `measure-mem.ps1` is below 250 MB (2026-12-18, plan appendix H). **v1 is done.**
- The phase 8 build (`main` at 8b85963) is installed in `/Applications/DeskPebble.app` and running since 2026-12-21 11:12; the phase 7 copy is in the Trash. Calendar + 1 note after the start: 51.9 MB, 5 processes, CPU about 0.05%. Real data: the calendar at 190 × 180, one note; `events.json` is version 3.

## Done this round

Second full code review, asked for by the user, then the three behaviours the user chose (plan section 7 and appendix M: problems, design, checks). On the branch `fix/second-review`, which starts from `fix/windows-install-hang` and so includes it; in its own pull request to `main`. Not in `/Applications`.
- `tray.rs` (`app_menu`), `main.rs`: our own macOS app menu, so ⌘Q saves the notes first and ⌘H does nothing; `RunEvent::Reopen` shows hidden windows.
- `window_manager.rs`: desk windows cannot be maximized; `building()` lets one window be built at a time; a minimized window's place is not saved.
- `popups.rs`, `src/editor/main.ts`: the editor's page asks for its day (`editor_target`); one save or delete at a time.
- `state.rs` (`try_update`), `commands.rs`: a change that cannot be written is undone and reported. `store.rs`: reading is tried again; a file that could not be kept is not overwritten at startup.
- `desktop/win.rs`: `on_foreground` releases its lock before it changes windows. **Not compiled.**
- `model.rs` (years below 1000 refused), `src/note/main.ts`, `src/shared/markdown.ts` (URLs ending in ")"), `src/tooltip/`.

- The user's choices: `src/editor/` asks in a bar before unsaved text is dropped (`leaveForm`; while a save runs, it waits in `next`), and its page sets the window's title (`editor_shows` in `popups.rs`); `src/note/` shows a red line while saving fails; "移除連結" (Remove link) on a bare URL lasts, stored as `https\://…` (`markdown.ts`, `plain`). The link box no longer sits under the lock button.

## Blockers / known issues

- **Windows: hang on the first launch after installing (reported 2026-12-21; exact mechanism not known; a fix is written, not tried on Windows).** Installing a new build over a running copy and starting it with the installer's last-page box "執行 DeskPebble" (Run DeskPebble): the first click on a date hangs the app; after a restart all is well.
  - The user's tests (reported 2026-12-22), neither hangs: (A) quit from the tray menu first, then install and start with the box; (B) install over the running copy, box unticked, wait a minute, start from the Start menu. So the installer's launch alone is not the cause (A), nor is the way the old copy ends alone (B); it seems to take both the old copy being closed by the installer and an early start. B changed two things (wait and launch method), so which one matters is open. Unproven best guess: WebView2 processes left over from the old copy, in the same data folder.
  - How the installer closes the old copy (Tauri CLI 2.13.1 `process.nsh`, tao 0.38.0 `event_loop.rs`): Restart Manager → `WM_ENDSESSION` → tao calls `std::process::exit(0)` at once. Our `quit` (`tray.rs`) does not run, so notes are not asked to save the last half second of typing either.
  - `open_editor` is already `async`, so it is not the synchronous-command deadlock.
- The review found two ways windows could be built or changed in the middle of each other on Windows (`building()`, `on_foreground`). Both are fixed; whether either has to do with the hang above is not known.
- Not checked in the real app: `RunEvent::Reopen`, the wrapping of long URLs in the hover popup, ⌘W and the editing keys, and "移除連結" (Remove link) from the right-click menu (see plan appendix M, "For you to confirm").
- Once `events.json` is version 3 (after the first event change in a phase 7 build), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- AI tools cannot drive native menus in the background; such checks are the user's. With the user's OK for full-screen control, the calendar's right-click menu can be checked in a test copy started with `--spike-normal-level` (on the desktop layer, a click counts as Finder's). A test copy with its own identifier runs beside the user's DeskPebble: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`, started with `--data-dir=<folder>`.
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Try the fix for the Windows hang.** The user builds it on Windows (branch `fix/second-review`, which has both fixes, or `main` once merged), quits the old copy from the menu, installs; then installs over the running new copy three times, with the last-page box ticked, clicking a date each time. If the installer does not build, open `src-tauri/windows/hooks.nsh`; if it still hangs, look for "not done after 5 s" in `deskpebble.log` and open `src-tauri/src/popups.rs` at that step.
2. **Merge and install.** The user merges the two pull requests (either order) and decides on installing the new build in `/Applications`, then goes through "For you to confirm" in plan appendix M; a problem in the unsaved-text bar would be in `src/editor/main.ts`, with plain URLs in `src/note/main.ts`.
3. **Phases 7 and 8 on Windows.** The user pulls `main` and builds it on the Windows 10 PC (docs/windows-build.md), then checks the calendar part of plan appendix B, the toast included; layout problems of the date fields would be in `src/editor/editor.css`, of the toast in `src/tooltip/tooltip.css`.
4. **Next feature.** The user picks it (v2 candidates: monthly and weekly recurring events, reminders, `.ics` import/export); discuss and write the plan in docs/implementation-plan.md before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
