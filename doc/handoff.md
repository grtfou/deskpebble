# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters. The history (what was built, checked and confirmed, phase by phase) is in docs/implementation-plan.md, section 7 and appendices C–O.

**Last updated:** 2026-12-27 11:50 (UTC+8)

## Status

- **GitHub:** `main` has phases 0–9, "About", version 0.5.0 and the third code review (branch `fix/third-review`).
- **macOS:** phases 0–9 are confirmed by the user. `/Applications/DeskPebble.app` uses the user's real data (one note; `events.json` version 3). On 2026-12-27 it confirmed the 2027 holidays of both countries by itself.
- **Windows 10:** phases 0–6 are confirmed (2026-12-18). Not built or tried there: phases 7–9, "About", the fix for the hang after installing, use without installing, and the second and third code reviews.
- **Tests:** 83 Rust (2 more run by hand) and 46 frontend pass on macOS.

## Done this round

**Third full code review (2026-12-27): five problems fixed, documents tidied.** Details, checks and what is left to confirm: plan appendix O.
- `src-tauri/src/window_manager.rs`, `popups.rs` (Windows): the style that keeps windows out of the taskbar and Alt+Tab is set again after every show, lock and unlock; the window library had been undoing it.
- `popups.rs`: the hover popup and the toast open on the screen of the date or window they belong to, also when that is under the Dock or taskbar (`pick_screen`).
- `desktop/mod.rs`: `move_window` places windows with the scale of the screen they go to (matters on macOS with screens of different scales).
- `holidays/mod.rs`: an update by itself waits 60 s first, so that a start without a network yet does not use up the day's try. `source.rs`: a date with an extra part in Japan's file is refused.
- `src/overview/`: when an event can't be deleted, a red line at the bottom says why.
- Documents: the plan's status, commands, data files and menu brought up to date; its copy of the source layout now points to doc/project.md; wrong weekdays in the calendar drawings; this file shortened.

## Blockers / known issues

- **Windows: hang on the first click on a date after installing over a running copy** (reported 2026-12-21). Cause not known for certain; a fix is in `main`, not tried on Windows. The user's tests, the best guess and the fix: plan section 7, "Fix: hang after installing on Windows".
- Don't use an older build with real data: builds from before phase 7 refuse `events.json` version 3.
- Open question to the user (asked 2026-12-26): should a dialog also appear when the automatic holiday updates have not succeeded by the end of December? Now such failures only go to the log. The AI recommends it. If yes: plan first, then `day_started` and `update` in `src-tauri/src/holidays/mod.rs`.

**Testing the app**
- Only one DeskPebble runs at a time, unless the test copy has its own identifier: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`. Start it with `--data-dir=<folder>`. Ask for it by that identifier in the computer-use tool: then the AI can take pictures of its windows and click in them, in the background.
- Native menus are the user's to check. With the user's OK for full-screen control, the calendar's right-click menu works in a test copy started with `--spike-normal-level`.
- To see a failed holiday update: `open -n --env https_proxy=http://127.0.0.1:9 <app> --args --data-dir=<folder>`, then "立即更新" (Update now).
- The Stop hook sees only uncommitted changes.

## Next Steps

1. **Install the third review's fixes** into `/Applications` (the user asked for it on 2026-12-27): build from `main`, quit the running copy, replace it. The items for the user to confirm are in docs/implementation-plan.md, appendix O.
2. **Windows, without installing** (the user does this later, on their own). Open docs/guide/build-windows.md, "Use DeskPebble without installing", and correct the steps where they differ from what the user sees. With that build the user goes through plan appendix B and the Windows item of appendix M (no maximizing). Where to look: menu, dialog and taskbar in `src-tauri/src/desktop/win.rs`; date fields in `src/editor/editor.css`; toast in `src/tooltip/tooltip.css`.
3. **Windows, the fix for the hang** (only matters with the installer). Quit the old copy from its menu, install (from 0.1.0: choose "Do not uninstall"); then install over the running new copy three times, last-page box ticked, clicking a date each time. If the installer does not build: `src-tauri/windows/hooks.nsh`. If it still hangs: "not done after 5 s" in `deskpebble.log` names the step in `src-tauri/src/popups.rs`.
4. **Next feature.** The user picks it (v2 candidates: monthly and weekly recurring events, reminders, `.ics` import/export); write the plan in docs/implementation-plan.md before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup), Node 24, Command Line Tools only (no Xcode). One 1920 × 1080 screen at 100%.
- nvm's `npm` and `npx` links are broken: run `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`. `npm run tauri build` calls `npm` by name, so put a small `npm` script that runs that file on `PATH` first (outside the repo).
- A first release build takes about 3.5 min, later ones 1.5–2 min.
- Type check of the Windows code (about 3 min; not a build), in `src-tauri`: `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<folder outside the repo> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`, with a stand-in `llvm-rc` on `PATH` that only creates the file named after `/fo`.
