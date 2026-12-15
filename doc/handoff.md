# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-16 05:51 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Tests pass on macOS (2026-12-16): 36 Rust (`cargo test`), 34 frontend (`npm test`).
- macOS is confirmed by the user in the real app, except the 24-hour run (plan appendix G). Phases 3–4 note checks, start at login and Quit all pass.
- The user runs DeskPebble from `/Applications/DeskPebble.app`: the build with the link box fix, without the new default calendar size (that only matters on a first launch). Real data: the calendar at 190 × 180, no notes, no events; `events.json` is version 2.

## Done this round

- `src/note/main.ts`: in the link box, clicking "確定" (OK) did nothing (Enter worked): WebKit does not focus a clicked button, so the field's `focusout` closed the box before the click. A `mousedown` handler on the box now keeps the focus in the field for clicks outside it. The user confirmed "確定" and "取消" in the real app.
- `src-tauri/src/model.rs`: the calendar's default size (`Geometry::default`) is now 190 × 180, the size the user uses (was 260 × 250); new test `default_calendar_size_is_the_chosen_one_and_not_below_the_minimum`. Decision log and plan 3.5 (settings example) and 5.1 updated.
- Note checks with the user (plan appendix G, "Note checks"): all pass, also "刪除便條…" and start at login.
- A new 24-hour run started 2026-12-16 05:46 (DeskPebble started at login): 52.7 MB, CPU 0.00% at 05:49 (appendix G, "24-hour run"). The run from 2026-12-15 18:42 ended when the user restarted DeskPebble.

## Blockers / known issues

- Once `events.json` is version 2 (after the first event change), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- Phase 5 (Windows): `src-tauri/src/desktop/win.rs` has never been compiled. This Mac's Rust has no Windows target; every API signature was checked against the crate sources. Only the user's Windows 10 PC can build it.
- AI tools cannot drive native menus or the menu-bar icon; such checks are the user's.
- After the history rewrite, any other clone (the user's Windows PC) no longer matches GitHub: re-clone, or `git fetch origin` then `git reset --hard origin/main` (this drops local changes).
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Finish the 24-hour run (plan appendix G, "24-hour run").** On or after 2026-12-16 05:49, check that DeskPebble was not restarted (`ps -o lstart -p $(pgrep -ix deskpebble)` should show 05:46:25), then run `scripts/measure-mem.sh deskpebble 60` and fill the "After 24 hours" column in both languages: memory should not have grown noticeably. If it was restarted, start the run again.
2. **Windows build (phase 5).** First the Windows PC's clone must match the rewritten history (see Blockers). Then ask the user for the result of the Windows 10 build. Steps are in docs/windows-build.md; compile errors will point into `src-tauri/src/desktop/win.rs`. Then go through plan appendix B with the user, and record the `scripts/measure-mem.ps1` numbers in plan appendix H.
3. **After these pass,** the user picks the next feature (v2 candidates: recurring events, reminders, `.ics` import/export).

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
