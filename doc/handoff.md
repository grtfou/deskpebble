# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters. The history (what was built, checked and confirmed, phase by phase) is in docs/implementation-plan.md, section 7 and appendices C–P.

**Last updated:** 2026-12-30 13:18 (UTC+8)

## Status

- **GitHub:** `main` has phases 0–9, "About", version 0.5.0 and the third code review (029da07, pull request 10).
- **Pull request, not merged yet:** phase 10 (export and import, monthly events), branch `feature/export-import`. Tested by the AI; the user tried it in a test copy on macOS on 2026-12-30 and reported no problems (export, replace and undo for certain; the rest: appendix P, "Still open").
- **macOS:** phases 0–9 are confirmed by the user. `/Applications/DeskPebble.app` is `main` at 029da07 (updated on 2026-12-27) with the user's real data (one note; `events.json` version 3). On 2026-12-27 it confirmed the 2027 holidays of both countries by itself. Still for the user to confirm: the macOS items of plan appendices O and P.
- **Windows 10:** phases 0–6 are confirmed (2026-12-18). Not built or tried there: phases 7–10, "About", the fix for the hang after installing, use without installing, and the second and third code reviews.
- **Tests:** 113 Rust (2 more run by hand) and 52 frontend pass on macOS.

## Done this round

**Phase 10 (2026-12-30): export and import, monthly events.** Design: plan section 7, phase 10. Checks, what the user tried and what is still open: appendix P. The AI wrote and reviewed the plan beforehand; at the user's request it is kept outside this repo. The user has not gone through its defaults (plan section 2, "Default, can change").
- `src-tauri/src/transfer/` (new): `sealed.rs` the encrypted file, `snapshot.rs` its content, the checks and the merging, `mod.rs` the steps, the undo and the update of the windows.
- `store.rs` (`save_all`, `decode`), `state.rs` (`change_everything`): events, notes and settings are replaced as one, or not at all.
- `model.rs`, `occurrences.rs`: `events.json` version 4 (`"monthly"`, `notify`), `notes.json` version 2 (`hideFromWidget`); monthly events, and the overview's order.
- `popups.rs`, `tray.rs`, `window_manager.rs`, `commands.rs`: the window `transfer`, its menu item, notes' windows that come and go with an import.
- `src/transfer/` (new), `src/editor/` ("每月", every month; "每年", every year), `src/overview/` (section "每月循環", every month), `src/note/` (event `note-replaced`), `src/shared/markdown.ts` (list marks are saved unchanged).

## Blockers / known issues

- **Windows: hang on the first click on a date after installing over a running copy** (reported 2026-12-21). Cause not known for certain; a fix is in `main`, not tried on Windows. The user's tests, the best guess and the fix: plan section 7, "Fix: hang after installing on Windows".
- Don't use an older build with real data once this one has saved: `main` at 029da07 refuses `events.json` version 4 and `notes.json` version 2 (it keeps them as `*.broken-<time>` and uses the `.bak`).
- Imported lists show as `- [ ] ` in notes; check boxes are the AI's proposal for the next step, not decided by the user, not started.
- Open question to the user (asked 2026-12-26): should a dialog also appear when the automatic holiday updates have not succeeded by the end of December? Now such failures only go to the log. The AI recommends it. If yes: plan first, then `day_started` and `update` in `src-tauri/src/holidays/mod.rs`.

**Testing the app**
- Only one DeskPebble runs at a time, unless the test copy has its own identifier: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`. Start it with `--data-dir=<folder>`. Ask for it by that identifier in the computer-use tool: then the AI can take pictures of its windows and click in them, in the background.
- The computer-use tool cannot hover, and refuses to drag in the calendar. To see the hover popup: build a copy of the code outside the repo whose calendar page sends `mouseover` to the dates by itself.
- The tool cannot type into a password field while the test copy is in front. To test an import: a copy of the code outside the repo that calls `transfer::run_import` by itself; it can also open the window `transfer`, which only the menu opens.
- The tool may refuse to click in other windows while a note's window is the main one (after a new note opened): start the test copy again.
- Native menus are the user's to check. With the user's OK for full-screen control, the calendar's right-click menu works in a test copy started with `--spike-normal-level`.
- To see a failed holiday update: `open -n --env https_proxy=http://127.0.0.1:9 <app> --args --data-dir=<folder>`, then "立即更新" (Update now).
- The Stop hook sees only uncommitted changes.

## Next Steps

1. **Phase 10: finish the pull request.** Look at it first (`gh pr view feature/export-import`); the user merges it. Then build from `main` and, with the user's OK, replace `/Applications/DeskPebble.app`: from then on the data files are at the new versions (see Blockers). What the user can still try: docs/implementation-plan.md, appendix P, "Still open". Problems in the window: `src/transfer/main.ts`; in the import: `src-tauri/src/transfer/mod.rs`.
2. **Windows, without installing** (the user does this later, on their own). Open docs/guide/build-windows.md, "Use DeskPebble without installing", and correct the steps where they differ from what the user sees. With that build the user goes through plan appendix B and the Windows item of appendix M (no maximizing). Where to look: menu, dialog and taskbar in `src-tauri/src/desktop/win.rs`; date fields in `src/editor/editor.css`; toast in `src/tooltip/tooltip.css`.
3. **Windows, the fix for the hang** (only matters with the installer). Quit the old copy from its menu, install (from 0.1.0: choose "Do not uninstall"); then install over the running new copy three times, last-page box ticked, clicking a date each time. If the installer does not build: `src-tauri/windows/hooks.nsh`. If it still hangs: "not done after 5 s" in `deskpebble.log` names the step in `src-tauri/src/popups.rs`.
4. **Next feature: the user picks it.** The AI proposes check boxes in notes (show `- [ ] ` and `- [x] ` as boxes to click; start in `src/shared/markdown.ts`); others: weekly recurring events, reminders, `.ics` import/export; write the plan in docs/implementation-plan.md before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup), Node 24, Command Line Tools only (no Xcode). One 1920 × 1080 screen at 100%.
- nvm's `npm` and `npx` links are broken: run `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`. `npm run tauri build` calls `npm` by name, so put a small `npm` script that runs that file on `PATH` first (outside the repo).
- A first release build takes about 3.5 min, later ones 1.5–2 min.
- Type check of the Windows code (about 3 min; not a build), in `src-tauri`: `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<folder outside the repo> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`, with a stand-in `llvm-rc` on `PATH` that only creates the file named after `/fo`.
