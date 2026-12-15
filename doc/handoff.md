# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-15 18:37 (UTC+8)

## Status

- Phases 0–5 of docs/implementation-plan.md are implemented and on GitHub. Phase 6 (new notes beside the calendar, event categories, the calendar's right-click menu) is done, confirmed by the user in the test build, committed on `main` and pushed to GitHub, together with the fixes of a code review.
- Tests pass on macOS (2026-12-15): 35 Rust (`cargo test`), 34 frontend (`npm test`). A release `DeskPebble.app` with all of phase 6 is built in `src-tauri/target/release/bundle/macos/`.
- Confirmed by the user in the real app: phases 0–2. macOS resources (plan appendix G): 92.2 MB, CPU 0.01%, 1.79 s until 6 windows show.
- The user runs DeskPebble every day from `/Applications/DeskPebble.app` (still the phase 5 build), with their real data. The phase 6 build is not installed there yet.

## Done this round

Phase 6, planned with the user and approved (decisions in the plan's decision log, results in its appendix J):
- `src-tauri/src/window_manager.rs`: `create_note` puts a new note beside the calendar (`note_by_calendar` reads the calendar window and its screen; `beside_calendar` is the pure rule: right, else left, below, above, only where the whole note fits on the calendar's screen; a taken spot moves 30 px down and away, at most 7 times, then the next side). The old middle-of-the-main-screen placement remains only for when there is no calendar window.
- `src-tauri/src/model.rs`: `EVENT_CATEGORIES` (11 ids, fixed order = editor order = calendar priority); `Event.category` and `EventInput.category` (optional, checked on save); `events.json` version 2 with an upgrade from version 1 (adds `"category": null`). `store.rs` has a test of the upgrade through real files. `commands.rs`: `save_event` stores the category.
- `src/shared/categories.ts` (new): names, colors and the self-drawn SVG badges (round, colored, white drawing); `dayCategories`, `findCategory`, `badge`. `tests/categories.test.ts` also checks that its ids match the Rust list.
- Calendar: the day number stays; the first category's badge is in the cell's top-right corner, with "+" under it for more categories; the dot only for days without categories (option B, the user's choice). Hover popup: a badge in front of each event. Event editor: category buttons ("無" plus 11, two rows of six) and badges in the day's list; the editor window is now 320 × 500.
- The user checked the test build: note placement, categories and the calendar menu all work (plan appendix J). The WebView's own "Reload" stays removed from the calendar (the user's choice: it is of no use there).
- Calendar right-click menu (the user asked for every tray item): `src-tauri/src/tray.rs` now builds the tray menu in `build_menu`; the tray uses it once, and `show_calendar_menu` builds a fresh one for each right-click (current check marks, same item ids, so `on_menu_event` handles both). `commands.rs` has the `show_calendar_menu` command (registered in `main.rs`); `src/calendar/main.ts` stops the WebView's own menu (it only had "Reload") and calls it.
- Docs (each with its zh-TW copy): doc/project.md, docs/implementation-plan.md (1.1, decision log, 3.5, 5.1–5.5, phase 6, appendix J), docs/guide/using.md.
- Code review of the phase 6 commit: two small findings, both fixed in a follow-up commit. Right-clicking the calendar now also forgets the hovered date, so the hover popup comes back after the menu closes (`src/calendar/main.ts`). An unknown category id from a hand-edited file is cleared when that event is saved from the editor (saving refuses unknown ids); `model.rs` and plan 3.5 now say so.
- Committed together with phase 6: the CLAUDE.md change of the round before (wrap-up item 4, agent-doc-only changes wait for the next feature commit).

## Blockers / known issues

- After the user installs a phase 6 build with their real data, `events.json` becomes version 2 on the first event change. An older build then refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- Phase 5 (Windows): `src-tauri/src/desktop/win.rs` has never been compiled. This Mac's Rust has no Windows target; every API signature was checked against the crate sources. Only the user's Windows 10 PC can build it.
- Phases 3–4 (macOS) are not confirmed. AI tools cannot drive native menus or the menu-bar icon, so the user has to check them (Next Steps 3).
- After the history rewrite, any other clone (the user's Windows PC) no longer matches GitHub: re-clone, or `git fetch origin` then `git reset --hard origin/main` (this drops local changes).
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Install phase 6.** To use the new build day to day, the user quits their copy and replaces `/Applications/DeskPebble.app` with `src-tauri/target/release/bundle/macos/DeskPebble.app` (see docs/guide/build-mac.md); their `events.json` becomes version 2 at the first event change (see Blockers).
2. **Windows build (phase 5).** First the Windows PC's clone must match the rewritten history (see Blockers). Then ask the user for the result of the Windows 10 build. Steps are in docs/windows-build.md; compile errors will point into `src-tauri/src/desktop/win.rs`. Then go through plan appendix B with the user, and record the `scripts/measure-mem.ps1` numbers in plan appendix H.
3. **macOS checks (phases 3–4, plan appendix A).** Ask the user to check: the note right-click menu (Bold, Set link, Remove link, Paper color; built in `show_note_menu`, `src-tauri/src/commands.rs`); clicking a link opens the browser; the tray menu (note opacity, Hide all / Show all, Start at login; `src-tauri/src/tray.rs`); a 24-hour run (`scripts/measure-mem.sh deskpebble 60`, memory should not keep growing). Fix what fails; record results in plan appendix G.
4. **After these pass,** the user picks the next feature (v2 candidates: recurring events, reminders, `.ics` import/export).

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
