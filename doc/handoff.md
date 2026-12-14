# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-15 06:52 (UTC+8)

## Status

- All phases (0–5) of docs/implementation-plan.md are implemented; `main` is pushed to GitHub.
- Tests pass on macOS (checked 2026-12-15): 26 Rust (`cargo test`), 29 frontend (`npm test`).
- Confirmed by the user in the real app: phases 0–2. macOS resources (plan appendix G): 92.2 MB, CPU 0.01%, 1.79 s until 6 windows show.
- The user runs DeskPebble every day from `/Applications/DeskPebble.app`, with their real data.
- Pull requests #1 (AI handoff docs, Stop hook) and #2 (English versions of the older documents) are merged into `main` (3f278d4).

## Done this round

- Merged pull request #1 (merge commit 8375eed), then #2 (3f278d4), into `main`, with the user's go-ahead. Local `main` is pulled and matches GitHub.
- Before that, in #2: English versions of README.md, docs/guide/ and docs/ (the Chinese originals are now `name.zh-TW.md`); git history rewritten so no commit names a product (`main` before the merges: 36fe012).
- The branches `docs/ai-handoff` and `docs/english-versions` still exist, locally and on GitHub.

## Blockers / known issues

- Phase 5 (Windows): `src-tauri/src/desktop/win.rs` has never been compiled. This Mac's Rust has no Windows target; every API signature was checked against the crate sources. Only the user's Windows 10 PC can build it.
- Phases 3–4 (macOS) are not confirmed. AI tools cannot drive native menus or the menu-bar icon, so the user has to check them (Next Steps 3).
- After the history rewrite, any other clone (the user's Windows PC) no longer matches GitHub. `git pull` there would mix old and new history: re-clone, or run `git fetch origin` then `git reset --hard origin/main` (this drops local changes).
- GitHub may keep serving the old commits by their SHA (for example from PR #1's force-push timeline) until its own cleanup; removing them for good needs GitHub Support.
- The Stop hook only sees uncommitted changes: work committed within the same turn is not checked. It loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Windows build (phase 5).** First the Windows PC's clone must match the rewritten history (see Blockers). Then ask the user for the result of the Windows 10 build. Steps are in docs/windows-build.md; compile errors will point into `src-tauri/src/desktop/win.rs`. Then go through plan appendix B with the user, and record the `scripts/measure-mem.ps1` numbers in plan appendix H.
2. **macOS checks (phases 3–4, plan appendix A).** Ask the user to check: the note right-click menu (Bold, Set link, Remove link, Paper color; built in `show_note_menu`, `src-tauri/src/commands.rs`); clicking a link opens the browser; the tray menu (note opacity, Hide all / Show all, Start at login; `src-tauri/src/tray.rs`); a 24-hour run (`scripts/measure-mem.sh deskpebble 60`, memory should not keep growing). Fix what fails; record results in plan appendix G.
3. **After both pass,** the user picks the next feature (v2 candidates: recurring events, reminders, `.ics` import/export).
4. **Cleanup, when the user agrees:** delete the merged branches `docs/ai-handoff` and `docs/english-versions`, and `.git/backup-before-rewrite.bundle` (the old history's backup).

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`.
- First release build takes about 3.5 min; later ones about 1.5 min.
