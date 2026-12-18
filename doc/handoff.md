# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-18 11:49 (UTC+8)

## Status

- Phases 0–6 of docs/implementation-plan.md are implemented and on GitHub (`main`, 92bb18e). Phase 6: new notes beside the calendar, event categories, the calendar's right-click menu (details in plan appendix J).
- Tests pass on macOS (2026-12-16): 36 Rust (`cargo test`), 34 frontend (`npm test`).
- macOS: everything confirmed by the user in the real app, and the 24-hour runs pass (plan appendix G).
- Windows 10 (phase 5): the user built `main` with no code changes and found everything in plan appendix B working; memory measured with `measure-mem.ps1` is below 250 MB (2026-12-18, plan appendix H). **v1 is done.**
- The user runs DeskPebble from `/Applications/DeskPebble.app`: the build with the link box fix, without the new default calendar size (that only matters on a first launch). Real data: the calendar at 190 × 180, one note, no events; `events.json` is version 2.

## Done this round

- Second 24-hour run on macOS (plan appendix G): idle for 24.7 hours, same process, no errors. 74.7 → 76.9 MB in total, main program 34.4 → 35.3 MB (heap in use 12.6 → 13.0 MB), CPU 0.00%. Recorded as passed: the first run's growth came from use, not a leak.
- Windows results recorded in plan appendix H from the user's report (build, appendix B, memory below 250 MB); doc/project.md no longer says `win.rs` was never compiled; the plan's status line says v1 is done.
- These docs go to GitHub through a pull request (the user asked for one).

## Blockers / known issues

- Once `events.json` is version 2 (after the first event change), an older build refuses it (keeps it as `.broken-<time>` and uses the `.bak`), so don't go back to an older build with real data.
- A second copy of DeskPebble exits at once while another runs (single-instance plugin), so the user must quit `/Applications/DeskPebble.app` before starting a test build.
- AI tools cannot drive native menus or the menu-bar icon; such checks are the user's.
- The Stop hook only sees uncommitted changes, and loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Next feature.** v1 is done. Ask the user which feature comes next (v2 candidates in doc/project.md: recurring events, reminders, `.ics` import/export), then discuss and write the plan in docs/implementation-plan.md (a new phase, and the decision log) before any code.

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`. `npm run tauri build` also calls `npm run build` by name, so put a small `npm` script that runs that `npm-cli.js` on `PATH` first (outside the repo).
- First release build takes about 3.5 min; later ones about 1.5–2 min.
