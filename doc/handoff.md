# DeskPebble: Handoff

English | [繁體中文](handoff.zh-TW.md)

The current state of work, for the next agent. How to read and update it is in CLAUDE.md. Keep it short and current: replace "Done this round" each time, and delete what no longer matters.

**Last updated:** 2026-12-15 06:16 (UTC+8)

## Status

- All phases (0–5) of docs/implementation-plan.md are implemented; `main` is pushed to GitHub.
- Tests pass on macOS (checked 2026-12-15): 26 Rust (`cargo test`), 29 frontend (`npm test`).
- Confirmed by the user in the real app: phases 0–2. macOS resources (plan appendix G): 92.2 MB, CPU 0.01%, 1.79 s until 6 windows show.
- The user runs DeskPebble every day from `/Applications/DeskPebble.app`, with their real data.
- Two pull requests wait for the user: #1 (`docs/ai-handoff`: CLAUDE.md, doc/, the Stop hook) and the one from `docs/english-versions` (this round; it contains #1's commits too).

## Done this round

- **Git history rewritten** (2026-12-15). Earlier commits named a commercial calendar app, a mouse model and an input method in `docs/implementation-plan.md` and `src/calendar/calendar.css`. `git filter-branch` reworded them in every commit of `main` and `docs/ai-handoff`; no commit message changed. Both branches were force-pushed: `main` is now 36fe012. A backup of the old history is in `.git/backup-before-rewrite.bundle` (local only).
- **English versions of the old documents.** README.md, docs/guide/using.md, build-mac.md, build-windows.md, docs/windows-build.md and docs/implementation-plan.md were renamed to `name.zh-TW.md` (content unchanged), and new English `name.md` files were written. Every pair has the same headings and a language-switch line at the top; Chinese files link to Chinese files, English to English. English documents quote the app's Chinese labels with their meaning in brackets.
- `docs/implementation-plan.md` (+ copy): section 3.3 now lists `CLAUDE.md` and `doc/`, and says each document has both versions.
- `doc/project.md` (+ copy): the "Chinese only" notes are gone; a new rule says how English documents quote Chinese interface labels; "Other documents" lists README.md and says the English versions were added on 2026-12-15.

## Blockers / known issues

- Phase 5 (Windows): `src-tauri/src/desktop/win.rs` has never been compiled. This Mac's Rust has no Windows target; every API signature was checked against the crate sources. Only the user's Windows 10 PC can build it.
- Phases 3–4 (macOS) are not confirmed. AI tools cannot drive native menus or the menu-bar icon, so the user has to check them (Next Steps 3).
- After the history rewrite, any other clone (the user's Windows PC) no longer matches GitHub. `git pull` there would mix old and new history: re-clone, or run `git fetch origin` then `git reset --hard origin/main` (this drops local changes).
- GitHub may keep serving the old commits by their SHA (for example from PR #1's force-push timeline) until its own cleanup; removing them for good needs GitHub Support.
- The Stop hook only sees uncommitted changes: work committed within the same turn is not checked. It loads only in sessions started after `.claude/settings.json` was created.

## Next Steps

1. **Merge the pull requests.** Run `gh pr list`. Ask the user whether to merge (merging is the user's call): #1 first, then the `docs/english-versions` one; or that one alone, since it holds #1's commits too. After merging, switch to `main` and pull. Once the user is happy with the rewritten history, `.git/backup-before-rewrite.bundle` can be deleted (ask first).
2. **Windows build (phase 5).** First the Windows PC's clone must match the rewritten history (see Blockers). Then ask the user for the result of the Windows 10 build. Steps are in docs/windows-build.md; compile errors will point into `src-tauri/src/desktop/win.rs`. Then go through plan appendix B with the user, and record the `scripts/measure-mem.ps1` numbers in plan appendix H.
3. **macOS checks (phases 3–4, plan appendix A).** Ask the user to check: the note right-click menu (Bold, Set link, Remove link, Paper color; built in `show_note_menu`, `src-tauri/src/commands.rs`); clicking a link opens the browser; the tray menu (note opacity, Hide all / Show all, Start at login; `src-tauri/src/tray.rs`); a 24-hour run (`scripts/measure-mem.sh deskpebble 60`, memory should not keep growing). Fix what fails; record results in plan appendix G.
4. **After both pass,** the user picks the next feature (v2 candidates: recurring events, reminders, `.ics` import/export).

## Environment notes (the developer's Intel Mac)

- Rust 1.99 from Homebrew (no rustup, so no Windows target), Node 24, Command Line Tools only (no Xcode).
- nvm's `npm` and `npx` links point to a deleted folder. Run npm as `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`, or use pnpm. `npm test` is just `node --test tests/*.test.ts`.
- First release build takes about 3.5 min; later ones about 1.5 min.
