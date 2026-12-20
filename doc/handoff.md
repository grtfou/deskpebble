# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-20 17:19 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Phase 7 (multi-day events, yearly events, event overview; approved by the user on 2026-12-20) is written and was checked by the AI in a test copy of the app (plan appendix K). It is in the pull request from `feature/multi-day-yearly-events-overview`. **The user has not tried it yet.**
- Tests pass on macOS (2026-12-20): 50 Rust (`cargo test`), 37 frontend (`npm test`).
- macOS: everything confirmed by the user in the real app, and the 24-hour runs pass (plan appendix G).
- Windows 10 (phase 5): the user built `main` with no code changes and found everything in plan appendix B working; memory measured with `measure-mem.ps1` is below 250 MB (2026-12-18, plan appendix H). **v1 is done.**
- The user runs DeskPebble from `/Applications/DeskPebble.app`: the build with the link box fix, without the new default calendar size (that only matters on a first launch). Real data: the calendar at 190 × 180, one note, no events (2026-12-20); `events.json` is version 2.

## Done this round

Phase 7; design in docs/implementation-plan.md ("Phase 7", 3.5, 5.2, 5.6).
- `src-tauri/src/model.rs`: events have `endDate` and `repeat`; `events.json` is version 3 (older files are upgraded); checks when saving.
- `src-tauri/src/occurrences.rs` (new): works out on which days an event shows, and the overview's order. `list_events`, the popup and the new `list_all_events` use it.
- `src-tauri/src/popups.rs`, `tray.rs`: the `overview` window, opened by "事件總覽…" (Event overview…) in the menu; `open_editor` takes an event id.
- `src/editor/`: start date, "連續事件" (multi-day) with end date, "循環事件（每年）" (yearly). `src/overview/` (new): the list with a trash can per event. `src/calendar/`, `src/tooltip/`, `src/shared/dates.ts`: marks on every day, range text.
- `src-tauri/Info.plist` (new): declares Traditional Chinese; without it macOS shows the date picker in English.
- Review fixes: the editor is 320 × 660, lower on a low screen (`editor_height` in `popups.rs`) and then scrolls; its note box no longer covers the lines below it (`editor.css`).
- Documents: plan, project.md and the user guide updated.

## Blockers / known issues

- Once `events.json` is version 3 (after the first event change in a phase 7 build), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- AI tools cannot drive native menus in the background; such checks are the user's. With the user's OK for full-screen control, the calendar's right-click menu can be checked in a test copy started with `--spike-normal-level` (on the desktop layer, a click counts as Finder's). A test copy with its own identifier runs beside the user's DeskPebble: `tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`, started with `--data-dir=<folder>`.
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **The user tries phase 7.** Go through plan appendix K, "For you to confirm", with the user; fixes go mostly into `src/editor/main.ts` and `src/overview/main.ts`. Then the user merges the pull request.
2. **Phase 7 on Windows.** The user builds it on the Windows 10 PC (docs/windows-build.md) and checks the calendar part of plan appendix B; layout problems of the date fields would be in `src/editor/editor.css`.
3. **After these pass,** the user picks the next feature (v2 candidates: monthly and weekly recurring events, reminders, `.ics` import/export).

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
