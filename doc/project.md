# DeskPebble: Project

English | [繁體中文](project.zh-TW.md)

What DeskPebble is, the rules for working on it, and how it is built. For the current state of work, see [handoff.md](handoff.md). How agents start and wrap up a task is in CLAUDE.md.

## Goal

A small app that lives on the desktop and does only two things:

- **Month calendar.** Click a date to add events. Dates with events show a dot, or the badge of the event's category; hovering a date shows its events.
- **Sticky notes.** Colored paper, bold text and clickable links.

Both can be dragged and resized, then locked in place. They sit above the desktop icons and below every normal window. The app runs all day, so **low resource use comes first**.

Platforms: macOS (Intel) and Windows 10. For the user's own use: no sync, no signing or notarization, no public release.

## Scope of v1

- Calendar: one month, weeks start on Sunday, week numbers on the left (the week that holds 1 January is week 1), today highlighted, previous and next month, click the title to go back to this month. One fixed dark look; opacity can be changed.
- Events: title (required), time (optional), note (optional), category (optional); several per day.
- Categories: 11 fixed ones (重要 important, 假日 holiday, 旅行 travel, 遊玩 fun, 派對 party, 醫療 medical, 商務 business, 工作 work, 待辦 to do, 購物 shopping, 個人 personal), each a round badge in its own color with a white drawing (our own inline SVG). The calendar keeps the day number and puts the badge of the day's first category (in that order) in the cell's top-right corner, with "+" under it when the day has more; days whose events have no category keep the dot. The hover popup and the event editor show the badge in front of each event.
- Multi-day events (連續事件) and repeating events (循環事件: every month or every year); an event can be both. Each is stored once, shows on all its days, and is always changed or deleted as a whole. A repeating event shows from its first day on. When a month has no such day (the 31st, or 29 February), it shows on the month's last day.
- Event overview (事件總覽), from the menu: date and title of every event; click one to edit it, or its trash can (two clicks) to delete it; no adding. Monthly events are in their own section at the top (by day), then the yearly ones (January to December), then the others by end date, latest first.
- Hover popup: our own window, not the native tooltip; appears after about 0.3 s.
- Success toast: after an event is added, changed or deleted, 「已新增事件」, 「已儲存變更」 or 「已刪除事件」 with a check mark in a dark rounded box, in the middle of the window where it happened (the editor or the overview; also after an export, an import and its undo); about 1.2 s, then a 0.3 s fade; clicks go through it. It uses the hover popup's window.
- Text not yet saved in the event editor: closing it, or going to another day or event, first asks in a bar at the bottom (save, discard, keep editing).
- Notes: any number, one window each; a new note appears beside the calendar (right, else left, below, above; staggered 30 px if a note is already there; always on the calendar's screen); no title field (use bold); 8 paper colors; bold and links (`http`, `https` and `mailto` only); pasting always gives plain text; autosave, with a red line at the bottom while saving fails (over 100,000 characters, or the file cannot be written); asks before deleting.
- Shared: lock positions; separate background opacity for the calendar and for notes; tray menu (macOS menu bar, Windows notification area), also shown by right-clicking the calendar; start at login; "About" (DeskPebble's icon, name, version, build date; only in the tray icon's menu). No settings window.
- Export and import (匯出與匯入, phase 10 in docs/implementation-plan.md), from the menu: everything in one encrypted file (`.dpbackup`, password of at least 12 characters), as a backup or for another device. An import merges (adds what is missing; of what both have, the one changed last stays) or replaces everything, and the last import can be undone once.
- Public holidays of Taiwan and Japan (phase 9 in docs/implementation-plan.md): days off only, a red (Taiwan) or blue (Japan) line under the day number, a red number too for Taiwan; the name in the hover popup; years not announced yet are worked out by the rules, up to 2050; "國定假日" in the menu with a switch per country and "立即更新" (Update now), which says in a system dialog what went wrong when it fails.

Not in v1: lunar calendar, light/dark themes, sync, italics/underline/lists in notes.
Candidates for v2: weekly recurring events, reminders, `.ics` import and export, check boxes in notes (lists from an import are shown as typed, `- [ ] `).

## Rules

**Working with the user**
- The user writes in Traditional Chinese. Reply in Traditional Chinese.
- Plan before code: discuss, write the plan down, get the user's agreement, then implement.
- Product decisions belong to the user. Record each agreed decision here and in the decision log of docs/implementation-plan.md.

**Documents**
- Every document has an English version (`name.md`) and a Traditional Chinese version (`name.zh-TW.md`) with the same content. Write the English one first, then the Chinese copy. AI agents read only the English version.
- The app shows its interface in Traditional Chinese. English documents quote a label in Chinese, then give its meaning: "鎖定位置" (Lock position).

**Git**
- Commits, merge commits and pull requests: English title, Traditional Chinese body.
- Nothing that goes into git (files, code comments, commit messages, PR text) may name a commercial product or another app. Describe DeskPebble in its own words, never "like X". Platform and toolchain names needed to build are fine (Windows, macOS, WebView2, Visual Studio Build Tools, Xcode Command Line Tools, font names). Check with `git grep -i` before each commit.
- `main` is the default branch. Remote: `github.com/grtfou/deskpebble`.

**Testing**
- Manual tests use the real app windows on the desktop (`/Applications/DeskPebble.app`, or `src-tauri/target/release/bundle/macos/DeskPebble.app` after a build). Never test in the Claude app's browser pane: it opens the raw HTML files, where the scripts do not run.
- Test with `--data-dir=<folder>` so the user's real data is not touched. The user's own copy in `/Applications` uses the real data.
- Synthetic mouse events cannot reproduce input-rate bugs; only the user's real mouse can.
- AI tools cannot drive native menus (the note and calendar right-click menus, the tray menu). Leave those checks to the user and list them in doc/handoff.md.
- Windows builds happen on the user's Windows 10 PC, not by cross-compiling from the Mac.

## Architecture

Tauri 2 (Rust) + TypeScript + Vite. No frontend framework, because every window loads its own copy. App identifier: `com.deskpebble.desktop`.

**Windows.** Each window is its own WebView process (about +8.5 MB each on macOS), so only the calendar and the notes stay open:

| Window | Lifetime |
|---|---|
| `calendar` | always open |
| `note-<id>` | always open, one per note |
| `tooltip` (hover popup, success toast) | made on the first hover or toast, then hidden and reused |
| `editor` (event editor) | made when a date is clicked, destroyed when closed |
| `overview` (event overview) | made from the menu, destroyed when closed |
| `transfer` (export and import) | made from the menu, destroyed when closed |

A calendar or note window that closes by accident (not deleted, not quitting) is rebuilt after about 2 s. After startup, one window is built at a time (`window_manager::building`, never locked on the main thread).

**Data flow.** Rust holds the only copy of the data (`state.rs`). Pages read and write it through Tauri commands (`src/shared/api.ts` → `commands.rs`) and never touch files. After a change, Rust emits an event so the affected windows redraw. What the user typed (events, note text) goes through `AppState::try_update`: if the file cannot be written, the change is undone and the page gets the error. An import changes events, notes and settings as one (`AppState::change_everything`, the only place that holds more than one of their locks).

**Data files.** In the app data folder (macOS `~/Library/Application Support/com.deskpebble.desktop/`, Windows `%APPDATA%\com.deskpebble.desktop\`): `events.json`, `notes.json`, `settings.json`, `holidays.json` (public holidays fetched from the governments; without it, the built-in ones are used), each with a `schemaVersion` and an upgrade path; and `before-import.json` (the data from before the last import, until it is undone).
- Writes go to `*.tmp`, are flushed to disk, then renamed over the file (on Windows the rename is retried for up to 0.2 s).
- Before the first write after each launch, the file is copied to `*.bak`. A file that cannot be read is kept as `*.broken-<time>`, and the `.bak` is used.
- Positions: `x`, `y` in physical pixels; `width`, `height` in logical pixels. Dates are local date strings, with no time zones. Move windows only with `desktop::move_window`, which needs the scale of the screen they go to: macOS works in logical pixels.
- `events.json` is at version 4: version 2 added `category` (a category id, or `null`), version 3 `endDate` (last day, or `null`) and `repeat` (`"yearly"`, or `null`), version 4 `repeat: "monthly"` and `notify`; `date` is the first day. `notes.json` is at version 2, which added `hideFromWidget`. DeskPebble only keeps `notify` and `hideFromWidget`, for the export file: nothing here uses them. Older files are upgraded when read. An older DeskPebble refuses a newer file (it keeps it as `*.broken-<time>` and uses the `.bak`).
- Only `occurrences.rs` works out on which days an event shows; the calendar, the editor's list and the popup all ask it.
- Only `holidays/` knows which days are public holidays: for each country and year, fetched data, else the official files built into the app (2026 and 2027, `holidays/data/`), else the rules of the law (`rules.rs`, up to 2050). Holidays are never put into `events.json`.
- Only `transfer/snapshot.rs` decides what an import accepts: every field is checked, since a file from outside is not trusted. An export passes the same check, so a file that would be refused is never made. Positions, the lock and the calendar's size are never changed by an import.
- A window whose title bar is off every screen (for example, an unplugged monitor) moves back to the main screen at launch and on "Show all".

**Note format.** A Markdown subset: `**bold**`, `[text](url)`, bare URLs shown as links, line breaks, the escapes `\*`, `\[`, `\]`, `\\`, and `https\://…` for a URL that is not a link (after "移除連結", Remove link; `<span data-plain-url>` in the editor). List marks at the start of a line (`- [ ] `, `- [x] `, `- `, and `\- ` for a line that is no list item) are shown and saved as they are: not escaped, never bold. The editor is `contenteditable`; `src/shared/markdown.ts` turns the DOM into lines of text runs, so WebKit (macOS) and Chromium (Windows) save the same text.

**Desktop layer** (`src-tauri/src/desktop/`)
- macOS (`macos.rs`): Accessory app (no Dock, no Cmd+Tab); window level just above the desktop icons; shown on every Space and not pushed away by Mission Control. Mouse events skip the input method unless text is being composed (this fixed multi-second selection lag with a 1000 Hz mouse and a third-party input method). An extra mouse-tracking area keeps hover working while the app is in the background. Transparent windows need `macOSPrivateApi`. The app has its own menu (`tray::app_menu`), which never shows but gives the windows their shortcuts (⌘Q quits like the tray menu, ⌘W, the editing keys).
- Windows (`win.rs`, built and checked on Windows 10 on 2026-12-18): `WS_EX_TOOLWINDOW` (no taskbar, no Alt+Tab), set again after every show, hide, lock and unlock, because the window library then writes its own styles (`make_tool_window`); owner set to the desktop window (Progman) so Win+D does not hide the windows, set again after Explorer restarts; a fallback that shows the windows again when the desktop comes to the front; WebView2 low-memory mode while a window is not focused.
- Windows installer (`windows/hooks.nsh`): before copying files (and before uninstalling), it starts the installed copy with `--quit`, which quits the running one as the menu does, and waits for it (5 s at most, then 3 s for WebView2). Otherwise the installer's own check makes the running copy exit at once, without saving the notes' last half second.
- Windows without installing (the user's choice, 2026-12-22): the same `deskpebble.exe`, built with `--no-bundle` and copied to any folder. No code of its own: the data stays in `%APPDATA%`, shared with an installed copy. Keeping the data next to the program was considered and not chosen.

**Source layout**

```
src/                frontend, one folder per window: calendar/ note/ editor/ overview/ transfer/ tooltip/
src/shared/         api.ts (commands), dates.ts (month grid, week numbers, ranges),
                    markdown.ts (note format), frame.ts (drag, resize, lock UI),
                    categories.ts (event categories: names, colors, SVG badges),
                    holidays.ts (marks and texts of public holidays),
                    errors.ts, theme.css
src-tauri/src/      main.rs (startup, plugins), model.rs (data types, input checks),
                    occurrences.rs (days an event shows on, overview order),
                    holidays/ (public holidays: mod.rs which days, when to update;
                    rules.rs the law, table 2026–2050; source.rs fetching and checking;
                    data/ the official files, data/test/ for tests only),
                    transfer/ (export and import: mod.rs the steps and the undo;
                    sealed.rs the encrypted file; snapshot.rs content, checks, merging),
                    state.rs (data in memory), store.rs (JSON files), commands.rs,
                    window_manager.rs (calendar and note windows, positions, lock),
                    popups.rs (event editor, event overview, export and import, hover popup
                    and toast), tray.rs,
                    applog.rs (log file), stall.rs (logs where building a window got stuck),
                    desktop/ (mod.rs, macos.rs, win.rs)
src-tauri/windows/  hooks.nsh: extra steps of the Windows installer
src-tauri/Info.plist  macOS: declares Traditional Chinese, so system parts (the date picker) use it
tests/              frontend unit tests (Node's built-in test runner)
scripts/            measure-mem.sh + memreport.swift (macOS), measure-mem.ps1 (Windows)
doc/                project.md, handoff.md (for AI agents), each with a .zh-TW.md copy
docs/               plan, Windows build steps, beginner guides
.claude/            settings.json + hooks/check-docs.sh (Stop hook, see CLAUDE.md)
.gitattributes      git keeps the official holiday files byte for byte
```

Release builds stop at the first panic (`panic = "abort"`), so code that reads fetched or imported files must return errors, never panic.

Plugins: single-instance, autostart, opener, dialog, plus Tauri's built-in tray icon. Window positions are kept in our own data files, not in a window-state plugin.

**Errors.** Rust errors (`log_error!`) and page errors go to `deskpebble.log` (macOS `~/Library/Logs/com.deskpebble.desktop/`, Windows `%LOCALAPPDATA%\com.deskpebble.desktop\logs\`). The log starts over past 256 KB. Release builds have no console. If building the editor or the hover popup is not done after 5 s, the log says at which step it stopped (`stall.rs`).

**Resources.** Event-driven, no polling: the only timer is the day-change check, at most once an hour. No idle animations. No network resources (CSP `default-src 'self'`). One exception, agreed on 2026-12-26 for the holidays: Rust, never the pages, may fetch from `data.gov.tw`, `www.dgpa.gov.tw` and `www8.cao.go.jp`, and only when the user chooses "立即更新" or an update day in November or December has come (then after a wait of 60 s, so that the network is up after logging in). `holidays/source.rs` is the only place that does, through the system's own `curl` (https only, no redirects). Release builds are optimized for size.
Targets on macOS, calendar + 5 notes, idle: memory ≤ 110 MB for all processes together, CPU ≈ 0% (≤ 0.1%), all windows shown within 2 s, no growth over 24 hours. Windows: record the numbers; act if memory is above 250 MB.

**Flags:** `--quit` (quits the running copy, then exits; opens nothing when none runs).

**Diagnostic flags:** `--data-dir=<folder>`, `--spike-debug` (overlay with frame and event stats), `--spike-normal-level` (normal window level), `--spike-ime-mouse` (mouse events through the input method again), `--spike-normal-memory` (Windows: no WebView2 low-memory mode), `--spike-no-desktop-owner` (Windows: fallback only).

**Version:** 0.5.0. To change it: `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, both lock files, and the installer's file name in docs/windows-build.md and docs/guide/build-windows.md. The build date in "About" comes from `src-tauri/build.rs`.

## Commands

```bash
npm ci                                  # install frontend packages
npm test                                # frontend tests
cd src-tauri && cargo test && cd ..     # Rust tests
npm run tauri build -- --bundles app    # macOS: DeskPebble.app
npm run tauri build -- --bundles nsis   # Windows: installer
npm run tauri build -- --no-bundle      # Windows: only deskpebble.exe (use without installing)
scripts/measure-mem.sh deskpebble 60    # macOS: memory and CPU over 60 s
```

## Other documents

Each one also has a Traditional Chinese copy (`name.zh-TW.md`). They were first written in Chinese; the English versions were added on 2026-12-15.

- README.md: what DeskPebble is, links to the documents below, developer commands.
- docs/implementation-plan.md: full design, decision log, manual test checklists (appendix A for macOS, B for Windows), and the results of each phase and code review (appendices C–O).
- docs/windows-build.md: steps to build, test and report on Windows 10.
- docs/guide/: beginner guides (using.md, build-mac.md, build-windows.md).
