# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-15 05:58 (UTC+8)

## Status

- All phases (0–5) of docs/implementation-plan.md are implemented; `main` is pushed to GitHub.
- Tests pass on macOS (checked 2026-12-15): 26 Rust (`cargo test`), 29 frontend (`npm test`).
- Confirmed by the user in the real app: phases 0–2. macOS resources (plan appendix G): 92.2 MB, CPU 0.01%, 1.79 s until 6 windows show.
- The user runs DeskPebble every day from `/Applications/DeskPebble.app`, with their real data.

## Done this round

- `CLAUDE.md` (+ `CLAUDE.zh-TW.md`): the agent workflow in three steps. Start: read doc/project.md and doc/handoff.md (both auto-loaded with `@` imports), open the first reply with 「已讀取交接進度，目前將從 … 繼續」, create the files if missing. While working: follow project.md. Wrap-up: update this file after each piece of work, without being asked.
- `doc/project.md` (+ copy): goal, v1 scope, rules, architecture, commands.
- `doc/handoff.md` (+ copy): this file, with the sections that CLAUDE.md requires.
- `.claude/settings.json` + `.claude/hooks/check-docs.sh`: Stop hook. From `git status`, it finds changed files modified after doc/handoff.md, and English `.md` files newer than their `.zh-TW.md` copies. If any, it stops the agent once with the list. It records each reminder in `.git/claude-docs-check.stamp`, so the same changes are not reported twice. Tested in a scratch repo: 8 cases, including a missing handoff and paths with spaces.
- `docs/implementation-plan.md` (appendix C, line 593): a commercial mouse model and input method name were reworded as "1000 Hz mouse" and "third-party input method". `git grep` now finds no product names in the repo.
- All of the above is committed on branch `docs/ai-handoff` and pushed, in pull request [#1](https://github.com/grtfou/deskpebble/pull/1) to `main`. Not merged yet.

## Blockers / known issues

- Phase 5 (Windows): `src-tauri/src/desktop/win.rs` has never been compiled. This Mac's Rust has no Windows target; every API signature was checked against the crate sources. Only the user's Windows 10 PC can build it.
- Phases 3–4 (macOS) are not confirmed. AI tools cannot drive native menus or the menu-bar icon, so the user has to check them (Next Steps 3).
- The Stop hook only sees uncommitted changes: work committed within the same turn is not checked. It loads only in sessions started after `.claude/settings.json` was created.
- Documents written before 2026-12-15 are Chinese only: README.md, docs/guide/, docs/implementation-plan.md, docs/windows-build.md.

## Next Steps

1. **Merge pull request #1.** Run `gh pr view 1`. If it is still open, ask the user whether to merge it (merging is the user's call). After it is merged, switch to `main` and pull.
2. **Windows build (phase 5).** Ask the user for the result of the Windows 10 build. Steps are in docs/windows-build.md; compile errors will point into `src-tauri/src/desktop/win.rs`. Then go through plan appendix B with the user, and record the `scripts/measure-mem.ps1` numbers in plan appendix H.
3. **macOS checks (phases 3–4, plan appendix A).** Ask the user to check: the note right-click menu (Bold, Set link, Remove link, Paper color; built in `show_note_menu`, `src-tauri/src/commands.rs`); clicking a link opens the browser; the tray menu (note opacity, Hide all / Show all, Start at login; `src-tauri/src/tray.rs`); a 24-hour run (`scripts/measure-mem.sh deskpebble 60`, memory should not keep growing). Fix what fails; record results in plan appendix G.
4. **After both pass,** the user picks the next feature (v2 candidates: recurring events, reminders, `.ics` import/export).

## Open questions for the user

- Add English versions of the documents written before 2026-12-15?
- In the commits before 3f78973 (from 0d68081 on), docs/implementation-plan.md still names a commercial product; 3f78973 removed it. Rewrite git history, or leave it?
## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`.
- First release build takes about 3.5 min; later ones about 1.5 min.
