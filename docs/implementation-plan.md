# DeskPebble implementation plan

English | [繁體中文](implementation-plan.zh-TW.md)

> Version: v1 (2026-12-14)
> Status (2026-12-30): v1 is done (2026-12-18). Phases 0–9 are implemented and confirmed on macOS; phase 10 (export, import, monthly events) is implemented, and you tried it on macOS without problems (what is still open: appendix P). On Windows 10, phases 0–6 are confirmed; everything written since 2026-12-20 is not tried there yet: phases 7–10, the fix for the hang after installing, "About", and the fixes of the second and third code reviews. The results of each phase and review are in appendices C–P; beginner guides are in `docs/guide/`.
>
> The app's menus and buttons are in Traditional Chinese; this document gives their English meaning.

DeskPebble is a small tool that stays on the desktop and does only two things: a **desktop calendar** and **sticky notes**. Both can be dragged where you want them and locked once they're in place. Low resource use comes first throughout.

---

## 1. Scope

### 1.1 Features in v1

**Calendar**
- One month in a grid, weeks start on Sunday; today is highlighted.
- Small week numbers on the left of each week (the week that holds 1 January is week 1).
- The title bar switches to the previous or next month; clicking the title goes back to this month.
- Clicking a date opens the event editor, where you can add, change and delete events; a day can have several.
- Dates with events show a small mark (a dot, or the badge of a category); resting the mouse on one for about 0.3 s pops up that day's list of events.
- Event fields: title (required), time (optional), note (optional), category (optional; added in phase 6). An event can last several days or come back every year (phase 7) or every month (phase 10).
- The event overview lists every event, to open or delete (phase 7).

**Sticky notes**
- Any number of notes, each its own window; **no title field**: use bold if you need a title.
- A new note appears beside the calendar (phase 6).
- 8 paper colors.
- **Bold** and **links**:
  - A typed or pasted `http(s)://` address becomes a link automatically.
  - Select text and press Cmd/Ctrl + K to set a link address.
  - Clicking a link opens it in the default browser.
- Autosave; asks before deleting.

**Shared**
- Drag to move, resize, then "lock position".
- Adjustable background opacity, set separately for the calendar and the notes.
- Tray menu: the menu bar icon on Mac, the notification area icon on Windows.
- Start at login.
- Export and import: everything in one encrypted file (phase 10).
- Platforms: macOS (Intel) and Windows 10.

### 1.2 Not in v1
- Lunar calendar (public holidays were added later, in phase 9)
- Light and dark themes (one fixed look)
- Sync, code signing, notarization, public release
- Italics, underline and lists in notes
- Weekly recurring events, reminders at a set time (v2 candidates; monthly events were added in phase 10)

---

## 2. Decision log

| Item | Decision | Source |
|---|---|---|
| Tech | Tauri 2 (Rust + the system WebView), one codebase | You confirmed |
| Platforms | macOS (Intel) + Windows 10; finish on the Mac first, then test on Win10 | You confirmed |
| Event fields | Title, time (optional), note (optional), category (optional, added 2026-12-15) | You confirmed |
| Event categories | 11 fixed categories, in this order: 重要 (important), 假日 (holiday), 旅行 (travel), 遊玩 (fun), 派對 (party), 醫療 (medical), 商務 (business), 工作 (work), 待辦 (to do), 購物 (shopping), 個人 (personal). They can't be added, renamed or recolored in v1 | You chose the categories and "fixed"; the order is a default and can change |
| Category icons | A round badge in the category's color with a white drawing; our own inline SVG, no image files | You confirmed |
| Categories on the calendar | The day number stays. The badge of the day's first category (in the order above) sits in the cell's top-right corner, with "+" under it when the day has more categories. A day whose events have no category keeps the dot | You chose this (option B) |
| Calendar right-click menu | The same menu as the tray icon's, with every item except "About" (since 2026-12-22). It replaces the WebView's own menu; its "Reload" is not kept, since reloading the calendar page brings nothing new (the data is on the Rust side and the page redraws itself) | You chose this |
| Where a new note appears | Beside the calendar, on the calendar's screen: right of it, else left, below, above. If a note is already there, the new one moves 30 px down and away from the calendar | You asked for this; the order and the 30 px step are defaults |
| Calendar default size | 190 × 180, the size you use every day (was about 260 × 250; changed 2026-12-16) | You decided |
| Multi-day events (連續事件) | A checkbox when adding an event: the clicked date is the start, and an end date is set. One record for the whole range, shown on every day of it | You asked for this (2026-12-20) |
| Yearly events (循環事件) | A checkbox when adding an event: the event comes back every year on the same date. One record for all years | You asked for this (2026-12-20) |
| Changing or deleting a multi-day or yearly event | Always the whole record: every day, every year. No exceptions for one day or one year | You chose this (2026-12-20) |
| A yearly event on 29 February | Shown on 28 February in years without a 29th | You chose this (2026-12-20) |
| Event overview (事件總覽) | Opened from the calendar's right-click menu. Lists only the date and the title; clicking an event opens it for changing; a trash can beside each event deletes it. No adding there. Yearly events have their own section at the top; the others are sorted by end date, latest first | You chose this (2026-12-20) |
| Success toast | After an event is added, changed or deleted (in the editor or the overview), a dark, semi-transparent rounded box with a white check mark and white text shows in the middle of that window for about 1.2 s, then fades out. Clicks go through it. Texts: 「已新增事件」 (Event added), 「已儲存變更」 (Changes saved), 「已刪除事件」 (Event deleted) | You asked for this; you chose adding, changing and deleting (2026-12-21); in the middle of the window, not the screen, because that is where the user is looking (you changed it on 2026-12-21) |
| Window of the toast | The hover popup's window is reused, so the toast costs no extra memory; a hover replaces a toast that is showing | You chose this (2026-12-21) |
| Installing over a running copy (Windows) | The installer first quits DeskPebble the way the menu does (`--quit`), then waits for it | You approved this (2026-12-22) |
| Event editor with text not yet saved | Leaving it (closing, another date or event) first asks in a bar at the bottom: save, discard, or keep editing. Nothing changed: no question | You chose this (2026-12-22) |
| A note that cannot be saved (over 100,000 characters, or the file cannot be written) | A red line at the bottom of the note, until it can be saved again | You chose this (2026-12-22) |
| "移除連結" (Remove link) on a bare URL | It stays plain text for good. The note format gets one more escape for it, `https\://…` | You chose this (2026-12-22) |
| "About" in the tray menu | Above "開機時啟動" (Start at login), only in the tray icon's menu, not in the calendar's right-click menu. Shows DeskPebble's own icon (not the system's exclamation mark), the app's name, the version and the day this version was last built | You asked for this (2026-12-22) |
| Version number | 0.5.0 (was 0.1.0 until then) | You decided (2026-12-22) |
| Windows without installing | Also offered, next to the installer: `deskpebble.exe` alone, built with `--no-bundle` and put in any folder. No code change; the data stays in `%APPDATA%`, shared with an installed copy. Not chosen: data in a folder next to the program | You chose this (2026-12-22) |
| Lunar calendar | Not done | You confirmed |
| Public holidays (國定假日) | Taiwan and Japan, from government sources only (phase 9). Until 2026-12-26: not done | You asked for this (2026-12-26) |
| How a holiday looks | A line under the day number, red for Taiwan and blue for Japan; a day off in Taiwan also has a red number | You chose this (option A, 2026-12-26). Not chosen: a colored cell, a small dot on the left |
| Taiwan's holidays without a day off | Not shown, and no switch for them: Japan has none, and Taiwan has too many | You chose this (2026-12-26) |
| Holidays of years not announced yet | Worked out by the rules and marked too, so plans for later years show them; official data replaces them at the next update | You asked for this (2026-12-26) |
| Network | The app stays offline, with one exception for the holidays: only while updating (you choose "立即更新", or an update day has come), and only the listed government sites | You decided (2026-12-26) |
| A failed "立即更新" | A system dialog with the reason and what to do, not a toast: a format changed by the government needs a new version of DeskPebble, and you have to know that | You asked for this (2026-12-26); the dialog is my suggestion |
| When holidays are updated | By itself in November, on several days, used only when two fetches agree (until the end of December if that fails); and "立即更新" (Update now) in the menu | You asked for November and several tries; the rest are defaults you accepted (2026-12-26) |
| Export and import | One encrypted file (`.dpbackup`) with all events, notes and settings, as a backup and to move data to another device (phase 10) | You asked for this (2026-12-30) |
| Password of an export | Always needed, at least 12 characters; there is no way back if it is forgotten | Part of the file format |
| What an import does | You choose each time: merge (the default) or replace everything. Merging adds what is missing and takes the version changed last of what both have; nothing is deleted. The calendar's place, its size and the lock never change | Default, can change |
| Undoing an import | The last one, once, also after a restart | Default, can change |
| Monthly events | "循環事件" (repeating event) now offers "每月" (every month) and "每年" (every year). A month without the day shows it on its last day. The file format has them, so an import needs them | Default, can change |
| Lists in imported notes | Shown as typed (`- [ ] `) and saved unchanged; real check boxes may come later | Default, can change |
| Note format | Bold + clickable links, no title field | You confirmed |
| Hover popup | Our own popup window (appears after about 0.3 s, several lines) | You confirmed |
| Look | Dark, semi-transparent style, no themes, weeks start on Sunday, adjustable opacity | You confirmed |
| Week numbers | A small week number on the left of each week; the week that holds 1 January is week 1 (the row that spans the new year counts as week 1 of the new year) | You asked for week numbers; the counting method is a default and can change to ISO 8601 |
| Sync / release | Not done, for your own use only | You confirmed |
| Set link text (Cmd/Ctrl + K) | Done | Default, can change |
| Clicking a link | A single click opens the browser | Default, can change |
| Pasted content | Always pasted as plain text (addresses still become links), so no other formatting comes in | Default, can change |
| Settings | No settings window; opacity and start at login are in the tray menu | Default, can change |
| Visual assets | All designed ourselves; no images from other software | Default |
| Frontend | TypeScript + Vite, **no framework such as React**, because every window loads its own copy | Default |

---

## 3. Architecture

### 3.1 Processes and windows

```
DeskPebble main program (Rust): data, tray, window management, platform settings
 ├─ calendar        calendar window (always open)
 ├─ note-<id> × N   note windows (always open, one per note)
 ├─ tooltip         hover popup (made on the first hover, then hidden and reused)
 ├─ editor          event editor (made when a date is clicked, destroyed when closed)
 ├─ overview        event overview (made from the menu, destroyed when closed)
 └─ transfer        export and import (made from the menu, destroyed when closed)
```

Each window is a WebView, that is, a separate web process. Measured on this Mac, each extra window adds about 8.5 MB. So:
- **Only the calendar and the notes stay open.**
- The editor, the overview and the export window are destroyed after use, giving the memory back.
- The popup is made only once and reused, so a hover doesn't start a new process each time (which would be slow).

### 3.2 Data flow

- **Rust is the only source of data.** The frontend reads and writes through Tauri commands and never touches files.
- After a change, Rust emits an event so the affected windows redraw. For example, after an event is saved, the calendar window is told to update its marks.
- Main commands:

| Command | Purpose |
|---|---|
| `list_events(from, to)` | Get what shows in a date range (both ends included), each event with the first and last day of that showing; the calendar passes the first and last day of its grid |
| `list_all_events()` | Every event once, in the overview's order |
| `save_event(event)` / `delete_event(id)` | Add, change, delete events |
| `list_holidays(from, to)` | The public holidays in a date range, of the countries that are switched on |
| `day_started()` | The calendar's page has loaded, or a new day has begun: Rust checks whether the holidays are due for an update |
| `open_editor(date, id)` | Open or focus the event editor, with event `id` in the form (`null`: a new event) |
| `editor_target()` / `editor_shows(date)` | The editor's page asks what to show once it has loaded; it tells which day it shows now, for the window's title |
| `show_tooltip(date, rect)` / `hide_tooltip()` | Show or hide the hover popup |
| `tooltip_ready()` / `place_tooltip(seq, w, h)` | The popup page gets its content after it loads; after layout it reports its size, and Rust positions and shows it |
| `toast_done(seq)` | The success toast has faded out; Rust hides the popup window |
| `show_calendar_menu()` | Show the calendar's right-click menu |
| `create_note()` / `show_note_menu(id, inLink)` | Add a note; show a note's right-click menu (bold, links, paper color, new and delete all go through the menu) |
| `get_note(id)` / `save_note_content(id, md)` | Read and write a note's content (the paper color is changed from the right-click menu) |
| `open_link(url)` | Open a link in the default browser; accepts only http, https and mailto |
| `get_settings()` / `set_locked(bool)` | Settings (opacity is changed only from the tray menu, so it needs no command) |
| `export_data(password)` | Encrypt everything and save it where the user chooses; false if they went back |
| `choose_import()` / `open_import(password)` | Choose a file; open it and say what it holds and what a merge would change. Rust keeps the content until the import or until the window closes (`forget_import()`) |
| `run_import(how)` | `"merge"` or `"replace"` |
| `last_import()` / `undo_import()` | When the last import was, if it can be undone; undo it |
| `report_error(message)` | An error in a page, for the log file |

### 3.3 Project layout

See "Source layout" in [doc/project.md](../doc/project.md), which is kept up to date. (This section had its own copy until 2026-12-27.)

### 3.4 Tauri plugins

| Plugin | Purpose |
|---|---|
| `tauri-plugin-single-instance` | Stops a second copy from running, so two programs never write the same file at once |
| `tauri-plugin-autostart` | Start at login (LaunchAgent on Mac, registry on Windows) |
| `tauri-plugin-opener` | Opens links in the default browser |
| `tauri-plugin-dialog` | Delete confirmation dialog; choosing the file of an export or import |
| Built-in `tray-icon` feature | Tray icon and menu |

Window positions are kept in our own data files; we **don't use** `tauri-plugin-window-state`. That way positions sit in the same place as note contents, and it's easier to handle windows that end up off screen after a monitor is unplugged.

### 3.5 Data files

Location (Tauri's app data folder, identifier `com.deskpebble.desktop`):
- Mac: `~/Library/Application Support/com.deskpebble.desktop/`
- Windows: `%APPDATA%\com.deskpebble.desktop\`

`events.json`
```json
{
  "schemaVersion": 4,
  "events": [
    { "id": "7f3c…", "date": "2026-12-14", "endDate": null, "repeat": null, "time": "14:30",
      "title": "Dentist", "note": "Bring the health insurance card", "category": "medical", "notify": true,
      "createdAt": "2026-12-14T05:30:00Z", "updatedAt": "2026-12-14T05:30:00Z" }
  ]
}
```
- `date` is the (first) day, a local date string, with no time zone conversion.
- `endDate` is the last day of a multi-day event (included), or `null` for one day. `repeat` is `"monthly"`, `"yearly"` or `null`. Such an event is stored once; `occurrences.rs` works out its days.
- `time`, `note` and `category` can be `null`. The time counts for every day of the event.
- `category` is one of `important`, `holiday`, `travel`, `fun`, `party`, `medical`, `business`, `work`, `todo`, `shopping`, `personal` (`EVENT_CATEGORIES` in `model.rs`; names, colors and icons in `src/shared/categories.ts`). Saving checks it. An unknown id already in the file is kept when the file is read and shown as no category; saving that event from the editor clears it.
- Version 2 added `category`. A version 1 file is upgraded when it is read (each event gets `"category": null`) and written as version 2 on the next save; the `.bak` of that launch still holds version 1. An older DeskPebble refuses a version 2 file: it keeps the file as `.broken-<time>` and uses the backup, so don't go back to an older build with real data.
- Version 3 (phase 7) added `endDate` and `repeat`, upgraded in the same way (both `null`); a build from before phase 7 refuses a version 3 file.
- Version 4 (phase 10) added `"monthly"` and `notify` (upgraded to `true`). `notify` belongs to the export format; DeskPebble only keeps it. A build from before phase 10 refuses a version 4 file.

`notes.json`
```json
{
  "schemaVersion": 2,
  "notes": [
    { "id": "a91e…", "content": "**Shopping**\nMilk, eggs\n[Recipe](https://example.com)",
      "color": "yellow", "hideFromWidget": false,
      "x": 1200, "y": 80, "width": 240, "height": 240,
      "createdAt": "…", "updatedAt": "…" }
  ]
}
```
- Version 2 (phase 10) added `hideFromWidget` (upgraded to `false`): it belongs to the export format, and DeskPebble only keeps it.

`settings.json`
```json
{
  "schemaVersion": 1,
  "locked": false,
  "calendar": { "x": 40, "y": 60, "width": 190, "height": 180, "opacity": 0.8 },
  "noteOpacity": 1.0,
  "holidays": { "taiwan": true, "japan": true }
}
```

`holidays.json` (phase 9; only what was fetched, so nothing of yours is lost without it)
```json
{
  "schemaVersion": 1,
  "taiwan": {
    "years": { "2027": [["2027-01-01", "開國紀念日"], …] },
    "unconfirmed": { "on": "2026-12-20", "years": { … } },
    "lastTry": "2026-12-27",
    "confirmed": 2027
  },
  "japan": { … }
}
```

`before-import.json` (phase 10): events, notes and settings from before the last import, in the form of an export's content (section 7, phase 10) plus the time (`at`). Deleted by the undo.

Units of the position fields:
- `x`, `y` are physical pixels (screen coordinates). On macOS, "physical" means the logical position times the scale of the screen the window is on, so on screens with different scales the ranges can overlap; the main screen is then assumed.
- `width`, `height` are logical pixels (not affected by display scaling).

**Safe writes**
1. Writes go to `*.json.tmp` first, are flushed to disk (fsync), then renamed over the file, so a crash can't corrupt it.
2. Before the first write after each launch, the original file is copied to `*.json.bak`.
3. When a file can't be read:
   - the `.bak` is read instead;
   - the broken file is kept, renamed to `*.json.broken-<time>`, and never overwritten.
4. Every file has a `schemaVersion`; when fields change later, upgrade functions convert it step by step.
5. An import replaces three files as one (`Store::save_all`): all three `*.tmp` files are written first, so a full disk changes nothing; if a rename then fails, the files already replaced are put back.

### 3.6 Note content format (a Markdown subset)

Only these:

| Syntax | Meaning |
|---|---|
| `**text**` | Bold |
| `[text](https://…)` | A link with its own text; only `http`, `https`, `mailto` |
| A bare `https://…` | Shown as a link automatically |
| Line break | Line break |
| `\*`, `\[`, `\]`, `\\` | Escapes |
| `https\://…` | A URL that is not a link (after "移除連結", Remove link; added 2026-12-22) |
| `- [ ] `, `- [x] `, `- ` at the start of a line | List marks (added 2026-12-30): shown as typed, saved unchanged, never bold. `\- ` starts a line that is no list item |

**Conversion**
- The editor is `contenteditable`.
- On save, the DOM is normalized into an intermediate structure of "lines → text runs (bold or not, link URL)", then written out as Markdown; loading does the reverse.
- This way the different HTML that the Mac (WebKit) and Windows (Chromium) produce converges on one format.

**Tests**: `markdown.ts` comes with unit tests covering round trips, escapes, links inside bold, empty lines and similar cases.

---

## 4. Desktop-layer windows

### 4.1 Shared behavior

**Look and system integration**
- Borderless, transparent background.
- Not shown in the Dock, the taskbar, Cmd+Tab or Alt+Tab.

**Layer**
- Above the desktop icons, below all normal windows.
- Other windows covering it is normal.

**Unlocked mode** (the default on first launch)
- Every window shows a dashed border.
- A drag area along the top edge (`startDragging`), and a resize handle in the bottom-right corner (`startResizeDragging`).
- A "🔒 固定位置" (Lock position) button in a corner locks all windows.

**Locked mode**
- No dragging or resizing.
- But you **can still click dates and edit notes**; mouse clicks don't pass through to the desktop.

**Adding a note**
- If currently locked, it switches back to unlocked automatically, so you can place the new note first.

**Creation order**
- Windows are created hidden and shown only after their position is set, to avoid a flash.

### 4.2 macOS

- **App type**: `ActivationPolicy::Accessory`, so it isn't in the Dock or Cmd+Tab.
- **Transparent background**: needs `macOSPrivateApi`. This only matters for the App Store; it's fine for personal use.
- **On the main thread** (getting the window through `objc2`), set:
  - Window level: one above the desktop icon level.
  - collectionBehavior:
    - `canJoinAllSpaces`: shown on every desktop Space.
    - `stationary`: not pushed away by Mission Control or by clicking the wallpaper to reveal the desktop.
    - `ignoresCycle`: not part of Cmd+` window switching.
- **To confirm by testing**:
  - whether Tauri (tao underneath) changes the level back when showing or focusing;
  - whether a borderless window can get keyboard focus;
  - whether Cmd+C/V/X/Z/A still work when the app shows no menu bar.

  These are all on the phase 0 checklist.

### 4.3 Windows (implemented and tested in phase 5)

- **Not in the taskbar or Alt+Tab**: Tauri's `skip_taskbar` hides only the taskbar button and Alt+Tab still shows it, so the `WS_EX_TOOLWINDOW` style is added too. The window library writes its own styles again whenever a window is shown, hidden, locked or unlocked, so ours is set again after each of these (since 2026-12-27).
- **Stay at the bottom**: `always_on_bottom`.
- **Not hidden by Win+D**:
  - Main approach: make the desktop window (Progman) the window's owner, a common approach for desktop gadgets.
  - Fallback: after detecting a "show desktop" event, put the windows back on the desktop layer.
- **High-DPI scaling**: positions are kept in physical pixels, sizes in logical pixels; moving between screens with different scaling needs testing.
- **WebView2 memory**: when the calendar and notes aren't in use (not focused), WebView2 is put in low-memory mode (`MemoryUsageTargetLevel = Low`), and back to normal on focus. `--spike-normal-memory` turns this off for comparison.
- **How the Win+D fallback works**: listen for "foreground window changed"; when the desktop (`WorkerW`/`Progman`) comes to the front, show the minimized or hidden calendar and notes again (except when the user chose "Hide all" from the menu).
- **Hover popup**: also gets the tool-window style, so it's not in the taskbar or Alt+Tab.
- **Dependencies**: WebView2 Runtime is usually already on Win10; if not, the installer downloads it.
- All Windows-only code is in `desktop/win.rs`. On a Mac it can only be type-checked, not built or tested.

### 4.4 Remembered positions and screen changes

- After a move or resize, saving waits about 0.5 s, so the file isn't written over and over during a drag.
- At launch, and on "Show all", every window is checked:
  - if its top drag area overlaps the usable area of every screen by less than 40 px (for example, an external monitor was unplugged),
  - it moves back to the main screen, a little above center, staggered so windows don't stack.

---

## 5. Interface design

### 5.1 Calendar

```
┌────────────────────────────────┐
│  ‹      2026 年 12 月       ›  │
│     日  一  二  三  四  五  六 │
│ 49  29  30   1   2   3   4   5 │   on the left: week numbers
│ 50   6   7   8   9  10  11  12 │
│ 51  13 (14) 15  16• 17  18  19 │   ( ) = today   • = has events
│ 52  20  21  22  23  24• 25  26 │
│  1  27  28  29  30  31   1   2 │   dates from the previous and next month are lighter
│  2   3   4   5   6   7   8   9 │
└────────────────────────────────┘
```
- Default size 190 × 180 (until 2026-12-16 about 260 × 250). Resizable; the font size scales with the window width.
- The Sunday column's text is reddish; today has a solid circle in the accent color.
- Dates from the previous and next month are lighter; clicking them also edits that day's events.
- **Right-click** (phase 6): the same menu as the tray icon's (5.5), without "About", instead of the WebView's own menu.
- **Event marks** (phase 6):
  - a day whose events have no category: a small yellow dot under the number (white on today);
  - a day with events of some category: the number stays, and the round badge of its first category (in the order of the decision log) sits in the cell's top-right corner, 0.8 of the font size, clear of the number's circle; "+" under the badge means the day has more categories. The dot is left out, since the badge already shows there are events.
- **Multi-day and repeating events** (phases 7 and 10): every day of the event has the normal mark, also in the months it runs into.
- **Public holidays** (phase 9): a red (Taiwan) or blue (Japan) line under the number; a red number too for Taiwan. Details in section 7.
- **Day change**:
  - A timer is set for the next midnight, but waits at most 1 hour each time (at most 24 very light checks a day). This is because the browser delays timers while the computer sleeps or the window is covered, which could miss the day change.
  - Moving the mouse into the calendar also checks once.

### 5.2 Event editor

- Appears next to the calendar when a date is clicked.
- A normal small window with a title bar, kept on top while open.
- Contents:
  - At the top, all of that day's events (sorted by time); click one to edit it.
  - Below, a form: title, start date (filled with the clicked date), "連續事件" (multi-day event) with its end date, "循環事件" (repeating event) with "每月" (every month) and "每年" (every year, chosen first), shown once the box is ticked, time (HH:mm, may be empty), category, note.
  - Multi-day and repeating events show their range and "每月" or "每年" in the day's list; while one is in the form, a line says that saving and deleting change the whole event.
  - Category: "無" (none) and the 11 categories as small buttons (badge and name), two rows of six; one click chooses. The day's list shows each event's badge in front of its time.
  - Buttons: "Save", "Delete", "Close". "Delete" needs two clicks: the first turns it into "Really delete?", and a second click within 3 seconds deletes.
- Shortcuts: Enter saves (Enter in the note field starts a new line), Esc closes (in a date field it first leaves the field).
- Saving an event with dates that no longer include the day on view switches the editor to the event's start date.
- Size 320 × 660 (500 high until phase 7); lower on a screen without that much room, and then the page scrolls.
- The window is destroyed when closed.

### 5.3 Hover popup

- Appears after the mouse rests on a date with events or a public holiday for about 0.3 s; disappears when the mouse moves away.
- Contents:
  - a date heading, for example "12 月 14 日（一）" (Mon, 14 December);
  - one line for each public holiday, with the country (phase 9);
  - the list of events: the time plus a bold title, with the note in small text below, at most about 6 lines;
  - an event with a category has its badge in front (14 px); when any event shown has one, every row keeps room for a badge, so the titles line up;
  - a multi-day or repeating event has its range and "每月" (every month) or "每年" (every year) in small text under the title.
- Appears below and to the right of the date cell by default; flips to the other side if it would go past the usable area of the screen the cell is on (also when the cell is under the Dock or the taskbar).
- Doesn't take focus, and the mouse passes through it; like the calendar, it appears on every desktop Space.
- macOS: while the app is in the background, WebKit tracks the mouse only when the system shows classic scroll bars (a mouse is connected); with only a trackpad, the calendar gets no hover when it isn't in front. So an always-active mouse-tracking area is added, and repeated move events are passed on only once.
- Flow: update the content → measure the size → resize the window → show.
- The same window shows the success toast (phase 8).

### 5.4 Notes

- Default size 240 × 240, minimum 160 × 120.
- A new note (from the tray menu, the note menu or the `create_note` command) appears beside the calendar, on the screen the calendar is on (its usable area, without the menu bar, Dock or taskbar):
  - 10 px to the right of the calendar, top edges lined up; if it doesn't fit there, to the left; then below, left edges lined up; then above. Near a screen edge, the note slides along that side to stay on screen.
  - If a note already sits at that spot (within 10 px), the new one moves 30 px down and away from the calendar, up to 7 times, then the next side is tried.
  - Positions are computed in physical pixels, with the note's size (240 × 240 logical) times the scale of the calendar's screen. Without a calendar window (while it is being rebuilt), the note goes to the middle of the main screen, as before.
- Right-click menu (the native system menu):
  - Bold (⌘B / Ctrl+B)
  - Set link… (⌘K / Ctrl+K)
  - Remove link (shown only when the cursor is on a link)
  - ───
  - Paper color ▸ yellow, green, pink, purple, blue, orange, gray, dark gray
  - ───
  - New note
  - Delete note…
- Links: hovering shows a pointing-hand cursor; one click opens the browser. To edit a link's text, move into it with the arrow keys, or use the right-click menu.
- When it saves: about 0.5 s after typing stops, when the note loses focus, and before the app quits.
- Dark gray paper uses white text; the other papers use dark text.

### 5.5 Tray menu

```
New note
Event overview…
──────────
✓ Lock position
Hide all / Show all
Calendar background opacity  ▸ 100% (opaque) 90% 80% 70% 60% 50%
Note background opacity      ▸ 100% (opaque) 90% 80% 70% 60% 50%
Public holidays              ▸ ✓ Taiwan  ✓ Japan  ─ Update now
──────────
Export and import…
About
✓ Start at login
Quit DeskPebble
```

Right-clicking the calendar shows this same menu (phase 6), without "About". It is built anew for each right-click, so its check marks show the current state, and its items have the tray items' ids, so a click does exactly the same thing.

On quit:
1. all notes are told to save at once;
2. wait at most 0.3 s;
3. quit.

### 5.6 Event overview

- "事件總覽…" (Event overview…) in the menu opens it beside the calendar, 340 × 420, resizable (at least 240 × 160). An ordinary window: other windows can cover it, and choosing the menu item again brings it to the front. Esc closes it.
- Three sections, each shown only when it has events:
  - "每月循環" (every month): by day, as "31 日" (the 31st) or "30 日–1 日";
  - "每年循環" (every year): January to December, as "03/05" or "12/24–12/31";
  - "一般事件" (other events): by end date, latest first, as "2026/12/22", "2026/12/24–12/31" or "2026/12/30–2027/01/02". On the same end date: all-day events, then the later time first.
- Each row has the date, the title and a trash can. Clicking the row opens the event in the editor, beside the overview. The trash can asks first ("確定刪除？", Really delete?) and deletes on a second click within 3 seconds.
- If an event can't be deleted (the file cannot be written), a red line at the bottom says why, until the next click on a trash can or change of the list.
- It can't add events. It redraws when the events change.

### 5.7 Visual style

- **Calendar**: dark semi-transparent background (about `rgba(25,25,25,α)`), white text, small rounded corners, a thin shadow. Opacity applies only to the background; the text stays clear.
- **Fonts**:
  - Mac: the system font (PingFang)
  - Windows: Microsoft JhengHei UI / Segoe UI
- **Notes**: light paper colors; opacity likewise applies only to the background.

### 5.8 Export and import (phase 10)

- "匯出與匯入…" (Export and import…) in the menu opens it beside the calendar: 340 × 380, not resizable, light, an ordinary window like the overview. Esc closes it.
- First page: "匯出資料…" (Export…), "選擇檔案…" (Choose a file…), and, when the last import can be undone, "復原上次匯入" (Undo the last import) with the time of that import.
- Export: the password twice, with a warning that a forgotten one can't be recovered; then the system's save dialog, with the name `deskpebble-YYYYMMDD.dpbackup`. Going back from the dialog keeps the page.
- Import: the password; then what the file holds, with "合併" (Merge) and "取代全部" (Replace everything). After a wrong password the field is selected, ready to type over.
- Replacing and undoing take two clicks within 3 seconds. Problems are shown in red on the page; success shows the toast: 「已匯出」 (Exported), 「已匯入」 (Imported) or 「已復原」 (Undone).

---

## 6. Resource control

**Principles**
1. **Event-driven, no polling.** The only timer is the day-change check (at most once an hour).
2. Nothing animates and no CSS transition runs while idle.
3. No frontend framework; each window loads only the JS/CSS it needs.
4. Only the calendar and the notes stay open; the editor is destroyed after use; the popup is made once and reused.
5. No external network resources. The CSP allows only local resources (`default-src 'self'`). The one exception, only in Rust, is the update of the public holidays (section 7, phase 9).
6. Rust release builds are optimized for size: `opt-level="s"`, `lto=true`, `codegen-units=1`, `strip=true`, `panic="abort"`.

**Targets** (Mac, calendar + 5 notes, measured after 1 minute idle)

| Item | Target |
|---|---|
| Memory (all related processes together, WebKit included) | ≤ 110 MB |
| CPU (1-minute average) | ≈ 0% (≤ 0.1%) |
| Launch until all windows show | ≤ 2 s |
| Running for 24 hours | memory doesn't keep growing |

**Windows**: record the measured numbers first. If they are above 250 MB, look at countermeasures such as WebView2 low-memory mode.

**How to measure**: `scripts/measure-mem.sh` sums the main program and all WebKit processes; the number matches the Memory column of Activity Monitor (phys_footprint).

---

## 7. Phases

After each phase I report the results; the next phase starts after you confirm.

### Phase 0: project skeleton and desktop-layer proof of concept
- Set up the Tauri 2 + Vite + TypeScript skeleton, with release optimization and capabilities (permission) settings.
- Make two test windows (one like the calendar, one like a note), apply the macOS desktop-layer settings, and add dragging and resizing.
- Write `scripts/measure-mem.sh`.
- **Checklist**:
  - correct window level (above the desktop icons, below normal windows);
  - shown on every desktop Space;
  - behavior under Mission Control, clicking the wallpaper to reveal the desktop, and Stage Manager;
  - not in the Dock or Cmd+Tab;
  - Chinese input works (including the Zhuyin input method);
  - Cmd+C/V/X/Z/A/B all work;
  - transparent background, dragging and resizing work;
  - memory and CPU meet the targets.
- **Done when**: everything on the list passes, or a workable alternative is recorded.

### Phase 1: data layer, tray, window management
- `model.rs`, `store.rs` (atomic writes, backups, recovery from unreadable files, version upgrades), `commands.rs`.
- Tray menu, single instance, Accessory mode.
- `window_manager.rs`: create and restore windows, save positions, fix windows that are off screen, lock/unlock (including the 🔒 button).
- **Done when**:
  - the Rust unit tests pass;
  - after restarting, window positions and the lock state are correct;
  - after breaking a file by hand, it recovers from `.bak`.
- **Phase 3 items done early** (phase 1 counts as done only once notes can save): `markdown.ts` with unit tests, save timing, plain-text paste, and the right-click menu's "New note" and "Delete note…" with delete confirmation.

### Phase 2: calendar
- Month grid (`dates.ts`, with unit tests: Sunday start, always 6 rows, leap years, year boundaries).
- Today highlight, month switching, event marks, day change.
- Event editor (add, change, delete), hover popup, calendar opacity.
- **Done when**:
  - a mark appears right after an event is saved;
  - the popup appears after about 0.3 s and stays on screen;
  - after changing the system time past midnight, the "today" highlight moves correctly.

### Phase 3: notes
- Already done in phase 1: `markdown.ts` (with unit tests), `contenteditable` editing, bold, showing auto-links, plain-text paste, delete confirmation, save timing.
- This phase: Cmd/Ctrl+K to set links, clicking opens the browser, bold/link/paper-color items in the right-click menu, 8 paper colors, note opacity.
- **Done when**:
  - bold and links are exactly the same after saving and reopening;
  - pasting from a web page brings in no other formatting;
  - links open in the default browser.

### Phase 4: polish for all-day use, and Mac acceptance
- Start at login, hide/show all, save before quitting.
- Package the `.app` and install it in the Applications folder.
- Go through the Mac manual checklist in appendix A, and observe 24 hours of running.
- **Done when**: the whole list passes and the resource targets are met. **At this point the Mac version is ready for daily use.**

### Phase 5: Windows version
- Implement `desktop/win.rs`: tool-window style, Win+D handling, high-DPI scaling, and WebView2 low-memory mode if needed.
- Write `scripts/measure-mem.ps1`.
- Build directly on your Win10 work PC (no cross-compiling from the Mac), and test per appendix B.
- Fix the problems you report, repeating until the list passes.
- **Done when**: all of appendix B passes, and the Windows memory numbers are recorded.

### Phase 6: note placement, event categories, calendar menu (2026-12-15)
- New notes appear beside the calendar (5.4).
- Right-clicking the calendar shows the tray menu (5.1, 5.5).
- Event categories: data (`events.json` version 2), editor, hover popup and calendar marks (3.5, 5.1–5.3).
- **Done when**: the Rust and frontend tests pass, and you confirm both in the real app (appendix J).

### Phase 7: multi-day events, yearly events, event overview (2026-12-20)

You approved this plan on 2026-12-20. Results are in appendix K.

**Data** (`events.json` version 3)
- Each event gets two fields; `date` is now the start date:
  - `endDate`: the last day, included (`YYYY-MM-DD`), or `null` for a one-day event;
  - `repeat`: `"yearly"` or `null` (text, so monthly or weekly can be added later without another format change).
- A version 2 file is upgraded when it is read: both fields are `null`.
- Checks when saving: the end date is not before the start date; a yearly event ends before its next year's start, so it never overlaps itself. An end date equal to the start date is saved as `null`.
- An event can be both multi-day and yearly (a holiday from 24 to 31 December, every year), also across New Year.

**Working out the days** (`src-tauri/src/occurrences.rs`, new)
- One function turns an event and a date range into the start and end dates that touch the range. The calendar, the day's list in the editor and the hover popup all use it, so they always agree.
- A yearly event shows from the year of its start date on, not before.
- `list_events(from, to)` returns each event with the dates of that occurrence; the calendar page marks every day in between. `list_all_events()` (new) returns every event once, sorted for the overview.

**Event editor**
```
標題  [聖誕連假            ]
開始日 [2026/12/24]            (start date; filled with the clicked date)
☑ 連續事件   結束日 [2026/12/31]   (multi-day; end date, shown only when checked)
☐ 循環事件（每年）               (yearly)
時間  [     ] 留空表示整天
類別  …
備註  …
```
- The start date can be changed. Opening an event from a day in the middle of its range, or from a later year, keeps its stored start date when it is saved.
- The time of a multi-day event applies to every day.
- For a multi-day or yearly event, the form says that saving and deleting change the whole event.
- `open_editor(date, id?)`: with an id, the editor opens with that event selected.

**Calendar and hover popup**
- Every day of a multi-day event has the normal mark (dot or badge); the marks' rules don't change.
- The popup and the day's list show the range ("12/24–12/31") and "每年" (every year) beside such events.

**Event overview** (new window `overview`)
```
┌ 事件總覽 ──────────────────┐
│ 每年循環                      │   (every year)
│ 03/05          媽媽生日   🗑 │
│ 一般事件                      │   (other events)
│ 2026/12/24–12/31 聖誕連假  🗑 │
│ 2026/12/22     牙醫       🗑 │
└────────────────────────┘
```
- Opened with "事件總覽…" (Event overview…) in the calendar's right-click menu. The tray icon has the same menu, so it is there too.
- Yearly events at the top, January to December; the others by end date, latest first, past events included.
- Clicking an event opens the event editor with that event selected.
- The trash can needs two clicks, like "刪除" (Delete) in the editor: the first turns it into "確定刪除？" (Really delete?), a second within 3 seconds deletes. There is no undo.
- A normal window (not always on top), resizable; made when opened and destroyed when closed, so it costs no memory while closed. Opening it again brings it to the front. Esc closes it. It redraws when events change.

**Steps**: (1) data, checks, upgrade and `occurrences.rs`, with tests; (2) calendar and popup; (3) editor; (4) overview window and menu item; (5) tests, a test build with a test folder, documents.

**Tests**
- Rust: the upgrade from version 2; the checks; occurrences (one day, a range, ranges that only touch the edge of the month, yearly, across New Year, 29 February, before the first year); the overview's order.
- Frontend: spreading occurrences over days; the date text of a range.
- Real app (you): the menu item, since AI tools cannot open native menus; then adding, changing and deleting both kinds of events.

**Done when**: the Rust and frontend tests pass, and you confirm the three features in the real app.

### Phase 8: success toast (2026-12-21)

You approved this plan on 2026-12-21. Results are in appendix L.

**What you see**
```
          ┌──────────────┐
          │      ✓       │
          │  已新增事件   │
          └──────────────┘
   (middle of the editor or the overview, about 1.2 s, then a 0.3 s fade)
```
- A dark, semi-transparent rounded box (about `rgba(20, 20, 20, 0.82)`, corner radius 12 px), a white check mark above white text.
- When: an event is added (「已新增事件」), changed (「已儲存變更」), or deleted in the editor or in the overview (「已刪除事件」). Only after success: a save that fails keeps showing its error in the form, with no toast.
- Where: the middle of the window where it happened (the editor or the overview), where the user is looking; kept on the screen if that window is partly off it. (First planned for the middle of the screen; you changed it on 2026-12-21.)
- It takes no clicks and no focus: the editor keeps the keyboard, and clicks go to whatever is below.
- A new toast replaces one that is still showing and starts its time again.

**How**
- The commands `save_event` and `delete_event` (`commands.rs`) start the toast themselves, after the data is saved. Tauri tells a command which window called it, so the editor and overview pages need no change.
- The toast uses the hover popup's window (`tooltip`, `popups.rs`): it already exists after the first hover, is transparent and lets clicks through. If it does not exist yet, it is made the same way as for a hover. The popup's state holds either a hover popup or a toast, with the same show numbers (`seq`), so a late answer never shows the wrong one; a hover replaces a toast, and a toast replaces a hover popup.
- Flow, as for the hover popup: Rust sends the text (`popup-show`) → the page lays out the box and reports its size (`place_tooltip`) → Rust centers the popup window on the calling window and shows it → when the page's 1.5 s fade ends, it tells Rust (`toast_done`), which hides the window if no newer show came in the meantime; Rust does the same 3 s after the toast shows, in case the page never tells. The fade is a CSS animation in the page; it runs only while a toast shows, so the "no idle animations" rule holds.
- `src/tooltip/`: a second layout (the toast box and our own inline SVG check mark) beside the hover popup's.

**Resources**: no new window and no new process; one short timer per toast, none while idle.

**Steps**: (1) Rust: popup state with two kinds, `show_toast`, centering on a window, the timed hide, with tests for the position and the show numbers; (2) the toast layout in `src/tooltip/`; (3) `save_event` and `delete_event` start it; (4) a test build with a test folder, documents.

**Tests**
- Rust: centering on a window (also on a second, scaled screen, and kept on the screen); a late hide or place for an older show does nothing.
- Real app: add, change and delete in the editor and in the overview; the toast is in the middle of that window, above it, gone after about 1.5 s; typing in the editor and clicking behind the toast still work; hovering a date right after a toast shows the hover popup normally.
- Windows: the same checks on the Windows 10 PC.

**Done when**: the tests pass and you confirm the toast in the real app.

### Fix: hang after installing on Windows (2026-12-22)

You approved this plan on 2026-12-22.

**Problem**: after installing a new build over a running copy and starting it from the installer's last page, the first click on a date hung DeskPebble. After a restart all was well.

**What your tests showed**: no hang when DeskPebble was quit from the menu before installing, and none when the new copy was started a minute later from the Start menu. So it seems to take both: the old copy closed by the installer, and an early start of the new one. The exact mechanism is not known; the best guess is that WebView2 processes of the old copy were still using the shared data folder. (The second test changed two things, the wait and the way it was started, so which of them matters is open.)

**How the installer closes the old copy** (read in Tauri CLI 2.13.1, `process.nsh`, and tao 0.38.0, `event_loop.rs`): the Restart Manager sends `WM_ENDSESSION`, and tao then calls `std::process::exit(0)` at once. Our `quit` (`tray.rs`) does not run, so the notes are not asked to save the last half second of typing either. It is not the deadlock of a synchronous command that builds a window: `open_editor` is `async`.

**Fix**: make every install like the first test.
- `--quit` (`main.rs`): a second copy started with it makes the running one quit as from the menu, notes saved first. When none runs, nothing opens.
- `src-tauri/windows/hooks.nsh`: before copying files, and before uninstalling, the installer starts the installed copy with `--quit`, waits up to 5 s for it to go, then 3 s more for WebView2. If it does not go, the installer closes it as before.
- `stall.rs`: if building the editor or the hover popup is not done after 5 s, the log says at which step it stopped.

**Checks (macOS, 2026-12-22, test copy)**: 56 Rust and 37 frontend tests pass; `--quit` with nothing running exits without opening or writing anything; with a copy running, both were gone after 0.6 s; a plain second launch leaves the running copy alone. The installer script can't be built on the Mac: it was only compared with the installer template and plugin of the Tauri version in use.

**Done when**: on Windows, three installs in a row over a running copy that has this fix, started from the last page, don't hang on a click on a date. The first install over an older copy may still hang, since that copy doesn't know `--quit`; quit it from the menu first.

### Follow-up to the second review: unsaved text, save warnings, plain URLs (2026-12-22)

You chose the three behaviours on 2026-12-22 (decision log). Results are in appendix M.

**Event editor: ask before dropping text**
- The form remembers how it looked when it was filled. "Changed" means it looks different now.
- Asked when: "關閉" (Close), Esc, the red close button or ⌘W; another date clicked in the calendar, or an event in the overview; another event in the day's list, or "＋ 新增事件" (New event). Clicking the date already on view keeps the form.
- The bar takes the place of the buttons at the bottom: 「還沒儲存」 (Not saved yet) with 「儲存」 (Save, then go on), 「放棄」 (Discard, then go on) and 「繼續編輯」 (Keep editing). Esc is "keep editing". If saving fails, the form stays with the error.
- The window's title changes only when the page really shows the other day: `open_editor` no longer sets it, the page asks for it (`editor_shows`).
- Quitting DeskPebble does not ask.

**Notes: show that saving failed**
- A red line at the bottom of the note with the reason, e.g. 「超過 100,000 字，新的內容沒有儲存」 (Over 100,000 characters, the new text is not saved). It goes away with the next save that works.

**Notes: a URL that is not a link**
- In the file: `https\://example.com`, a backslash before the colon. On screen: a `<span data-plain-url>` around it, which the automatic linking leaves alone. Setting a link on it (⌘K) makes it a link again.
- Older files read as before: a backslash the user typed was always written as `\\`. An older DeskPebble shows the extra backslash, so `notes.json` stays at version 1.

### "About" in the tray menu (2026-12-22)

You approved this plan on 2026-12-22, with the version number changed to 0.5.0.

**What you see**
- The tray icon's menu gets "About", right above "開機時啟動" (Start at login). The calendar's right-click menu does not get it; its other items stay the same.
- Choosing it opens a small system dialog with DeskPebble's own icon and one button, "確定" (OK):
```
DeskPebble
版本：0.5.0              (Version)
編譯日期：2026-12-22     (Build date)
```
- Choosing it again while the dialog is open does nothing.

**How**
- `tray.rs`: `build_menu` is told whether it builds the tray's menu or the calendar's, and adds `tray:about` only to the tray's. `show_about` opens the dialog on its own thread, one at a time: no new window, no new process.
- The dialog (`desktop::show_info`): the dialog plugin, used at first, only has the system's icons, and showed an exclamation mark on macOS. So it is opened directly: `CFUserNotification` with the bundle's `icon.icns` on macOS (the same dialog the plugin opens), `MessageBoxIndirectW` with the program's own icon on Windows. `objc2-core-foundation`, which the plugin already brought in, is now named in `Cargo.toml` too.
- Version: read from the app itself (`version` in `tauri.conf.json`), so the dialog never needs a change. A new version number goes into `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and both lock files.
- Build date: `build.rs` stores the time of the build in the program; it shows as a date in Taiwan time (UTC+8), with the date code already in `model.rs`. `build.rs` also watches `dist/`, which every `npm run tauri build` writes anew, so every build gets its own date, also when no code changed.

**Tests**
- Rust: the date from a build time, also just before and after midnight in Taiwan.
- A test build on macOS: the date in the program is the day of the build. The menus are yours to check, since AI tools cannot drive them: "About" is above "開機時啟動" in the tray menu, not in the calendar's; the dialog shows the right name, version and date.
- Windows: the same checks on the Windows 10 PC.

**Installing 0.5.0 over 0.1.0 on Windows**: the version is newer now, so the installer shows a page it did not show before, with "Uninstall before installing" already chosen. That way runs the uninstaller, which turns "開機時啟動" (Start at login) off and has a box for deleting the app's data. Choose "Do not uninstall" instead (from the installer template of Tauri CLI 2.13.1; not tried on Windows).

**Checks (macOS, 2026-12-22)**: 59 Rust and 42 frontend tests pass. A test copy carries version 0.5.0, starts beside the installed DeskPebble and logs no errors. The stored build time stays when nothing changed, and is new after `dist/` is written again with the same code. You confirmed the menus, the version and the date in the test copy on 2026-12-22, and asked for DeskPebble's icon instead of the exclamation mark. You then confirmed the icon in a second test copy (AI tools are not allowed to see system dialogs). The Windows code, all of it, passes a type check done on the Mac (`cargo check`, no linking); it was not built or run on Windows.

**Done when**: the tests pass and you confirm the menus and the dialog in the real app. (Done on macOS, 2026-12-22; Windows is open.)

### Phase 9: public holidays of Taiwan and Japan (2026-12-26)

You made the choices and approved this plan on 2026-12-26, with one addition: a failed "立即更新" must be plain to see, since a site may change its format one day and DeskPebble then needs a new version.

**What you see**
```
 15      20      1        (day number)
 ──      ──      ──
 red     blue    red|blue
 Taiwan  Japan   both on the same day: left half Taiwan, right half Japan
```
- A 2 px line at the bottom of the cell; a day off in Taiwan also gets the red day number of a Sunday. The dot, the badge, "+" and today's circle stay as they are. Days of the previous and next month are lighter, as now.
- Only days off, make-up days (補假) included. Japan has no public holiday without a day off (Act on National Holidays, article 3). Taiwan's days without a day off (about 35 a year) are not shown, and there is no switch for them.
- Hover popup: one line for each holiday above the events, with the country and the official name: 「台灣　中秋節」, 「日本　敬老の日」. A day worked out by the rules, not announced yet, says so: 「台灣　國慶日（推算）」. The popup now also shows on a day that has a holiday but no event.
- Menu (tray icon and calendar), under the opacity items: 「國定假日 ▸」 (Public holidays) with 「✓ 台灣」 (Taiwan), 「✓ 日本」 (Japan) and 「立即更新」 (Update now).
- Holidays are not events: they are not in the event overview or the editor, cannot be changed or deleted, and `events.json` does not change.

**Which days: three layers, the first one that has the year wins**
1. Official data the app fetched (`holidays.json`).
2. Official data built into the app: 2026 and 2027, so it works right after installing, without the network.
3. Worked out by the rules, for the later years up to 2050. Later official data replaces it, year by year and country by country.

Nothing shows before 2026 or after 2050: the official tables of lunar dates and equinoxes end in 2050.

**Sources** (governments only)

| Data | Source | Fetched by the app |
|---|---|---|
| Taiwan, days off | Directorate-General of Personnel Administration (DGPA), office calendar, [data.gov.tw dataset 14718](https://data.gov.tw/dataset/14718). By its own rule the next year is out by 30 June, at the latest 31 August | yes |
| Japan, days off | [Cabinet Office](https://www8.cao.go.jp/chosei/shukujitsu/gaiyou.html), `syukujitsu.csv`; the next year is out in February | yes |
| Taiwan, rules | [Act on memorial days and holidays](https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=D0020095) (articles 4, 5, 6, 8) and the DGPA's directions on make-up days (points 3 and 4, 2025) | no, code |
| Taiwan, lunar dates | Central Weather Administration, [data.gov.tw dataset 157677](https://data.gov.tw/dataset/157677) (2022–2050) | no, built-in table |
| Tomb Sweeping Day (清明節) | The same dataset has it only up to 2028; later years from the usual formula, equal to the Hong Kong Observatory's calendars for all of 2026–2050 | no, built-in table |
| Japan, equinoxes | [National Astronomical Observatory of Japan](https://www.nao.ac.jp/faq/a0301.html) (2020–2050, "for reference") | no, built-in table |

The lunar dates must come from this table, not from the system's or a library's Chinese calendar: the one in Node puts Lunar New Year 2027 on 7 February, the official date is 6 February.

**Rules for later years**
- Taiwan: 1 January, 28 February, 4 April, Tomb Sweeping Day, 1 May, Dragon Boat Festival, Mid-Autumn Festival, 28 September, 10 October, 25 October, 25 December, and five days from the day before Lunar New Year's Eve to the third day of the new year.
  - Children's Day (4 April) on the same day as Tomb Sweeping Day: the day before is off; if that day is a Thursday, the day after.
  - On a Saturday, the working day before is off; on a Sunday, the next one. For Lunar New Year the DGPA may choose either side; we take the days after, as in every calendar from 2017 to 2027.
  - If the first working day after Lunar New Year is a Friday, the make-up day of 28 February may move there (point 4; only 2037 before 2050).
- Japan: the 16 holidays; one on a Sunday moves to the next day that is not a holiday; a day between two holidays is off too.
- Checked on 2026-12-26 with a script: Taiwan 2026 and 2027 (the years under the present law) are the same as the official calendars, day by day. For 2022–2025, with the holidays of that time, only bridge days (no longer done), the day before New Year's Eve and the holidays added in 2025 differ. Japan: 2007–2018 and 2022–2027 are all the same (2019–2021 had special laws).
- Two holidays on the same day (28 September 2042) count as one day off, with one make-up day; the law only speaks about Children's Day.
- What the rules cannot know: a change of the law, a one-time holiday, and which side the make-up days of Lunar New Year go.

**Updating**
- **By itself, only in November and December**, for the next year: on 1, 8, 15 and 22 November, then every 7 days until 27 December; if DeskPebble was not running that day, the next time it runs in those months. It stops for the year as soon as the data is confirmed.
- Confirmed means: two fetches on different days gave the same data. Only then it is used. Each country counts on its own, so a problem with one does not hold up the other.
- A failed fetch is tried again the next day, at most once a day. The data in use stays.
- **"立即更新"** fetches at once and uses the data as soon as it passes the checks. A toast in the middle of the calendar says 「已更新國定假日」 (updated) or 「國定假日沒有變動」 (no change). This is the way to get a change of the law during the year: in 2025 Taiwan added days off for the same year.
- **When "立即更新" fails**, a system dialog (the one "About" uses) stays until you close it, so it can't be missed. For each country it says what happened, and what to do:
  - no connection, or the site is down: check the network and try again later;
  - the site answers, but not with what DeskPebble knows (another format, a file that has moved, a year that should be out by now is missing): DeskPebble probably needs a new version. The dialog gives the reason in a few words, to pass on when it gets fixed.
  - two rare ones: `curl` does not start, or the data cannot be saved.
  - The last line says where the log file with the details is.
  - The calendar keeps the holidays it had; a country that worked is updated all the same.
- A year not published yet is no failure: Taiwan's next year is expected from September on, Japan's from March on.
- Each update fetches this year and the next. No new timer: the calendar's day-change check (at most once an hour) and the start of the app tell Rust to look at the date.
- An update by itself waits 60 s before it fetches: right after logging in or waking up, the network may not be there yet, and a failure uses up the day's only try. (Added on 2026-12-27, appendix O.)

**Network: the one exception to "no network"**
- When: only in the two cases above. Every request goes through one function, which needs to be told which of the two it is.
- Where: `https` to exactly `data.gov.tw`, `www.dgpa.gov.tw` and `www8.cao.go.jp`, a fixed list in the code. The address of Taiwan's file comes from the data.gov.tw answer and must be on the list too. Redirects are not followed. (Tried on macOS: all three work this way.)
- At most 4 requests per update, 30 s and 2 MB each. Nothing about the user is sent.
- How: the `curl` that is part of macOS (`/usr/bin/curl`) and Windows 10 (`System32\curl.exe`), started by its full path, without the user's curl settings (`-q`), and gone afterwards. No network library in the app, so no memory while idle. **Not tried on Windows yet.**
- The pages stay without network: the CSP does not change.

**Checks before data is used**
- Taiwan: the expected header; every day of the year exactly once, in order, with the right weekday; the day-off mark is 0 or 2; 105 to 135 days off; 1 January, 28 February and 10 October are off. Two files for one year: the last one listed (a corrected version). UTF-8 and Big5 both occur.
- Japan (Shift_JIS): the expected header; real dates in order; 1 January is there; 15 to 25 days a year.
- Anything else (an error page, half a file) counts as a failed fetch and goes to the log.

**How**
- `src-tauri/src/holidays/` (new): `rules.rs` (the rules and the table for 2026–2050), `source.rs` (fetching, reading, checking), `mod.rs` (the three layers, when an update is due). The official data for 2026 and 2027 is built into the program as the files the governments published, read by the same code as a fetched file.
- `holidays.json` in the data folder: the official days by country and year, the last fetch that is not confirmed yet, the date of the last try, and the year confirmed. If it is lost or broken, the built-in data is used.
- `settings.json` gets `holidays: { taiwan: true, japan: true }`; a missing field means "on", so the version stays 1.
- Commands `list_holidays(from, to)` and `day_started()`; event `holidays-changed`. `TooltipContent` also gets the day's holidays.
- New crate: `encoding_rs`, to read Big5 and Shift_JIS.

**Steps**: (1) rules, table and built-in data, with tests; (2) calendar line and popup; (3) menu and settings; (4) fetching, checks and "立即更新"; (5) the November update; (6) a test build with a test folder, memory measured again, documents (also `docs/guide/using.md`).

**Tests**
- Rust: the rules against the official 2026 and 2027 of both countries and Japan's earlier years; the special cases (2028: 4 April twice; 2037; 2042: two holidays on 28 September); reading real files in all three encodings; each check refuses a damaged file; other hosts, `http` and redirects are refused; the update days, also with the computer off, a failure and a confirmed year; the text of the failure dialog for each kind of failure; the first fetch is not used, the second equal one is; official data replaces a worked-out year.
- Frontend: the marks of a cell (Taiwan, Japan, both, with a dot, a badge, today).
- Real app: the calendar at 190 × 180; the popup; "立即更新" with and without a network. The menu is yours to check.
- Windows: the same, `curl.exe` first of all.

**Done when**: the tests pass, the memory targets still hold, and you confirm it in the real app.

### Phase 10: export and import, monthly events (2026-12-30)

You asked for backup and restore, and for a way to move data to another device. The AI wrote and reviewed the plan first; at your request that plan is not in this repo. This section describes what was built.

**The file** (`.dpbackup`)

| Bytes | Content |
|---|---|
| 0–3 | `DPB1` |
| 4 | Format: 1 |
| 5 | Key derivation: 1 = PBKDF2-HMAC-SHA256, 256-bit key |
| 6–9 | Rounds, big-endian: 600,000 when writing; 600,000 to 5,000,000 are accepted |
| 10–25 | Salt, random |
| 26–37 | Nonce, random |
| 38– | AES-256-GCM ciphertext with its 16-byte tag; the 38 bytes before it are the additional authenticated data |

- Password: Unicode NFC, then UTF-8, so the same password typed on another keyboard gives the same key. 12 to 256 characters.
- Content: `{"events": …, "notes": …, "settings": …}`, each the complete content of its data file (3.5) with its own `schemaVersion`; older versions are upgraded.
- At most 20 MB. An export is opened again before it is written, and read again after.

**Checks.** A file from outside is not trusted. Before anything changes, every field is checked: ids (letters and digits only, since they become part of window names, and unique), real dates and times, lengths, known categories, colors and kinds of repeating, at most 10,000 events and 1,000 notes. One odd value refuses the whole file. A wrong password and a damaged file give the same message; a file from a newer version says to update DeskPebble. An export passes the same checks, and names the item that would be refused.

**Importing**
- Merge: an event or note with an unknown `id` is added; with a known one, the later `updatedAt` wins, and on a tie nothing changes. The settings stay. The page first says how many would be added and updated; with nothing to do, the button is off.
- Replace everything: events, notes, the opacities and the holiday switches. Two clicks.
- Notes that are here already keep their window's place. New ones go where the file says if a screen has that place, else beside the calendar.
- The notes are told to save first, as on quitting. With the event editor open, the import is refused, so that no text is lost. Hidden windows are shown again.
- `before-import.json` is written before the change; without it, no import.

**Monthly events**
- Start and end each move to the same day of the month, or to its last day, always counted from the original dates.
- One showing must end before the next one starts, on every calendar: in the same month, or in the next one on a day before the start day and before the 28th. Otherwise: 「每月循環的事件，長度不能超過一個月」 (a monthly event can't be longer than a month).

**How**: `src-tauri/src/transfer/` (new), `Store::save_all`, `AppState::change_everything`, the window `transfer`. New crates: `aes-gcm`, `pbkdf2`, `sha2`, `getrandom`.

**Done when**: the tests pass, the memory targets still hold, and you confirm it in the real app. Results: appendix P.

### Later (v2 candidates)
Weekly recurring events, reminders at a set time, .ics import and export, check boxes in notes.

---

## 8. Testing

- **Automated tests**
  - Rust: `cargo test`, covering store (atomic writes, `.bak` recovery, version upgrades), model validation, the days an event shows on, window positions, the public holidays (rules, reading and refusing files, when to update), and export and import (the encrypted file, checks, merging, undo, failed writes).
  - Frontend: Node's built-in test runner (`npm test`, no extra packages), covering `markdown.ts` (round trips), `dates.ts` (month grid, week numbers), categories, holiday marks, and the texts of export and import.
- **Manual tests**: desktop-layer behavior can only be checked by hand, so the checklists in the appendices are ticked off item by item.
- **Resource measurements**: the measuring script runs at the end of every phase, and the numbers are recorded.

---

## 9. Risks and countermeasures

| Risk | Impact | Countermeasure |
|---|---|---|
| Tauri changes our macOS window level when showing or focusing | Windows end up above normal windows | Check in phase 0; if needed, reapply the level after the relevant events |
| Borderless windows can't get keyboard focus, or shortcuts fail without a menu bar | Can't type in notes, or can't copy and paste | Check in phase 0; if needed, keep a hidden "Edit" menu or handle shortcuts ourselves |
| The browser delays timers while the window is covered | The day change doesn't show right away | The timer waits at most 1 hour each time; moving the mouse in also checks |
| WebKit and Chromium `contenteditable` behave differently | The note format differs between platforms | Always normalize into the intermediate structure before saving; test on Win10 |
| Win+D handling on Windows can't be tested on a Mac | Problems in the Windows version surface late | The code is isolated in one file, with a main approach and a fallback; test on Win10 |
| Side effects of making the desktop window (in another process) the owner: the two programs' input queues get attached; when Explorer restarts, the desktop window is replaced, so our windows lose their owner and may be closed along with it | DeskPebble freezes when Explorer freezes; Win+D hides the windows again; the calendar and notes disappear | When the desktop comes to the front, set the new desktop window as owner again; windows closed by accident are rebuilt after about 2 s; `--spike-no-desktop-owner` uses only the fallback; compare both approaches on Win10 |
| WebView2 memory is high on Windows | Misses the low-resource target | Low-memory mode; if needed, fewer windows kept open |

---

## 10. What I need from you

1. **Before phase 0**: agree to my installing frontend packages (npm) and the Tauri CLI in the project. (Agreed, 2026-12-14)
2. **Build environment on the Win10 work PC** (phase 5): needs Node.js, Rust (rustup) and Visual Studio Build Tools (Desktop development with C++). WebView2 Runtime is usually already on Win10. Install and build steps are in `docs/windows-build.md`.
3. **Testing on Win10**: test each item in appendix B, run the measuring script, then report the results (screenshots or text are both fine).

---

## Appendix A: Mac manual checklist

**Desktop layer and system integration**
- [ ] Windows sit above the desktop icons and below normal windows
- [ ] When switching desktop Spaces, they're visible on every Space
- [ ] Mission Control and clicking the wallpaper to reveal the desktop don't push the windows away
- [ ] With Stage Manager on, the behavior is recorded and acceptable
- [ ] Not in the Dock or Cmd+Tab; the menu bar icon works

**Editing and format**
- [ ] Notes accept Chinese input (Zhuyin); Cmd+C/V/X/Z/A/B/K all work
- [ ] Bold and links are unchanged after saving and reopening; clicking a link opens the browser; pasting from a web page gives plain text

**Position and lock**
- [ ] When unlocked, windows can be dragged and resized; when locked they can't, but dates can still be clicked and notes edited
- [ ] Adding a note switches back to unlocked; 🔒 locks everything
- [ ] After unplugging an external monitor and restarting the app, the windows return to the main screen

**Calendar**
- [ ] Adding, changing and deleting events; marks; the popup appears after about 0.3 s and stays on screen
- [ ] After midnight, the "today" highlight is correct (including after sleep and wake)

**All-day use and resources**
- [ ] Start at login; input typed just before quitting isn't lost
- [ ] Memory ≤ 110 MB, CPU ≈ 0%, no steady growth over 24 hours

## Appendix B: Windows 10 manual checklist

**Desktop layer and system integration**
- [ ] Windows sit above the desktop icons and below normal windows
- [ ] After Win+D and the "Show desktop" button at the far right of the taskbar, the windows are still there
- [ ] After restarting "Windows Explorer", the calendar and notes are still there (or come back by themselves within about 2 s), and Win+D afterwards doesn't hide them
- [ ] Not in the taskbar or Alt+Tab, also after locking, unlocking, "隱藏全部" (Hide all) and "顯示全部" (Show all), and while the hover popup shows; the notification area icon and menu work

**Editing and format**
- [ ] Notes accept Chinese input (Zhuyin / New Zhuyin); Ctrl+C/V/X/Z/A/B/K all work
- [ ] Bold and links save in the same format as the Mac version; clicking a link opens the default browser

**Position and lock**
- [ ] Dragging, resizing and locking all work; at 100% / 125% / 150% display scaling, positions and sizes are correct
- [ ] Multiple monitors (if any): after moving a window to another screen and restarting, its position is correct; the hover popup and the toast show on the calendar's screen, also for dates under the taskbar

**Calendar**
- [ ] Adding, changing and deleting events; the popup works
- [ ] Multi-day and yearly events: the date fields and their picker, marks on every day; everything in the 320 × 660 editor is visible, or can be scrolled to on a low screen
- [ ] "事件總覽…" (Event overview…) opens from both menus; changing and deleting from it; choosing it again brings the window to the front
- [ ] "About" is above "開機時啟動" (Start at login) in the notification area icon's menu, not in the calendar's; the dialog shows DeskPebble's own icon, its name, the version and the day of the build
- [ ] Adding, changing and deleting an event (in the editor and in the overview) shows 「已新增事件」, 「已儲存變更」 or 「已刪除事件」 in the middle of that window, above it; gone after about 1.5 s; the editor keeps the keyboard; clicks go through it
- [ ] Monthly events: "每月" (every month) and "每年" (every year) appear when "循環事件" is ticked; one on the 31st shows on 30 April
- [ ] "匯出與匯入…" in both menus: export (the save dialog, the toast), import the file again (merge, replace, wrong password), undo; a file made on the Mac opens too
- [ ] Public holidays: the red and blue lines and the red numbers; the names in the popup; "國定假日" (Public holidays) in both menus switches each country; "立即更新" (Update now) shows a toast, without a console window appearing, and with the network off a dialog that names both countries

**All-day use and resources**
- [ ] Start at login; input typed just before quitting isn't lost
- [ ] Installing over a running copy (one with `--quit`), three times: the installer doesn't ask to close DeskPebble; start it with the last page's box; clicking a date opens the editor; a note typed in just before is saved
- [ ] Record the `measure-mem.ps1` memory numbers and Task Manager's CPU

## Appendix C: phase 0 results

Test setup: Mac mini (Intel i5-8500B, 16 GB), macOS 15.8, Tauri 2.13.1, release build.

### Automated checks (2026-12-14, all passed)

| Item | Result |
|---|---|
| Window level | Both windows at `-2147483602`, one above the desktop icon level (`-2147483603`), below normal windows (`0`) |
| Dock / Cmd+Tab | ActivationPolicy is accessory; not shown |
| Menu bar icon | Present; its menu has "Quit DeskPebble" |
| Launch time | Calendar + 5 notes all shown within 1.05 s (target ≤ 2 s) |
| `.app` size | 3.35 MB |
| Build time | First debug build about 2.5 min, release about 3.5 min; later incremental release builds about 1.5 min |

### Resource measurements (`scripts/measure-mem.sh`)

| Scenario | Memory | CPU |
|---|---|---|
| Calendar + 1 note, idle 30 s | about 55–60 MB | 0.04% |
| Calendar + 5 notes, idle 60 s | **84.4 MB** (target ≤ 110 MB) | **0.08%** (target ≤ 0.1%) |

Observations:
- Each extra note adds about 8 MB, that is, one more WebContent process.
- On the first launch the system may start two extra `MTLCompilerService` processes (Metal shader compilation, about 18 MB); they don't appear on later launches.
- CPU rises briefly while the mouse or keyboard is in use, and returns to about 0% when you stop.

### Manual checks (done)

You confirmed by hand on 2026-12-14: the desktop-layer, editing and dragging parts of appendix A all work.

### Reports from manual checks and follow-up

| Report | Status |
|---|---|
| Bold doesn't work; there is a pen but no eraser | That test was done in Claude's browser pane. The pane shows the page as a raw file, so the code doesn't run, and the pen is the pane's own tool. In DeskPebble, selecting text and pressing ⌘B works. The shortcut now checks the physical key (`e.code`). |
| Links can't be clicked or added | That's a phase 3 feature; clicks were deliberately blocked in phase 0. |
| Selecting text with the mouse stutters and the range is hard to control | **Fixed, and you confirmed it in the real app (2026-12-14).** In an editable area, WebKit first hands every mouse event to the input method (`NSTextInputContext handleEvent:completionHandler:`), and sends it to the page only after the input method replies. Your 1000 Hz mouse sends about 1000 events a second, and the third-party input method you use replies more slowly than that, so the queue keeps growing and the delay reaches several seconds. The calendar isn't editable, so it isn't affected. Fix (`route_mouse_past_input_method` in `desktop/macos.rs`): when no text is being composed, mouse events go straight to the page; while composing, they still go to the input method, so a click can still commit the composition. `--spike-ime-mouse` turns the fix off for comparison. |

Diagnostic launch flags:
- `--spike-debug`: shows, in the bottom-left corner of each window, the visibility state, frames per second, mouse events, the longest frame gap and the event delay.
- `--spike-normal-level`: no desktop layer; windows at the normal level, for comparison.
- `--spike-ime-mouse`: turns off the fix that keeps mouse events away from the input method, for comparison.
- `--data-dir=<path>`: use another folder (added in phase 1, so tests don't touch the real data).
- Phase 0's `--spike-notes=N` and `--spike-note-at=X,Y` were removed: notes are now restored from the data file; to measure several notes, add them from the menu bar.

## Appendix D: phase 1 results

### Automated checks (2026-12-14)
- All 19 Rust unit tests pass (`cargo test`):
  - store: atomic writes leave no `.tmp`; a `.bak` backup before the first write after each launch; broken files are renamed, kept, and recovered from `.bak`; defaults are used when the `.bak` is broken too; files in a newer format aren't overwritten; version upgrades; the plan's three example files all load; missing fields get defaults.
  - model: dates (leap years included), times, event field checks, ids, timestamps, the note JSON format.
  - window positions: on-screen windows don't move; off-screen windows move back to the main screen, staggered; new notes are staggered; Retina scaling.
- All 26 frontend unit tests pass (`npm test`): Markdown round trips (bold, links, auto-links, escapes, empty lines, Chinese text right next to a URL, URLs with parentheses, filtering dangerous links), the HTML structure WebKit produces, week numbers and the month grid.
- Checked in the real app with a test folder (`--data-dir`):
  - the first launch shows only the calendar and writes no files;
  - notes are restored to their positions from the data file; a note placed off screen (x=5000) moves back to the middle of the main screen, the new position is saved, and a `.bak` backup is made before saving;
  - after breaking `notes.json` and restarting: the broken file is kept as `notes.json.broken-<time>`, and the content is recovered from `.bak`.

### Real-app checks (2026-12-14)
- Screenshots stopped working for a while; these were done after they came back:
  - text typed in a note is saved to `notes.json` within 2 s; after restarting, the text is still there and URLs have become links;
  - after clicking "🔒 固定位置" (Lock position), `settings.json` records the lock, and every window's dashed border and handles disappear together; after restarting it is still locked;
  - your own data showed: positions and sizes after dragging and resizing were saved; adding a note while locked unlocks automatically; deleting an empty note from the right-click menu works.
- Found and fixed: after deleting a note and adding a new one, the new note landed on top of an existing note. It now goes to the first free staggered position.
- Added an error log: page errors are written to `~/Library/Logs/com.deskpebble.desktop/deskpebble.log` (it starts over past 256 KB). Release builds have no developer tools, so this will also help find problems on Windows.

### For you to confirm
- The three menu bar items (New note, Lock position, Quit);
- deleting a note that has content, from the right-click menu, asks first;
- after quitting and reopening, every note's position, size and content are unchanged.

## Appendix E: phase 2 results

### What was built
- Calendar: dates with events show a small yellow dot below (a white dot on today's cell); it updates right after an event is saved or deleted.
- Clicking any date (including the previous and next month) opens the event editor to the right of the calendar, or on the left if there's no room on the right. If it's already open, clicking another date switches straight to that day.
- Event editor: that day's events are listed at the top; click one to load it into the form below and change it. The title is required, the time may be empty (all day), the note may have several lines. Enter saves (except in the note field), Esc closes; pressing Enter while choosing characters in the input method doesn't save by mistake.
- Hover popup: appears after 0.3 s; lists at most 6 items, with the rest shown as "還有 N 項…" (N more…); notes at most 6 lines. The popup lays itself out and measures its size first; then Rust picks the position from the screen's usable area (below and to the right of the date cell by default, flipping left or up if it would overflow).
- Day change: a timer for the next midnight (waiting at most 1 hour), plus a check when the mouse enters the calendar. On a day change, if you're looking at the month of "today", it moves to the new month.
- Clicking the title "2026 年 12 月" (December 2026) goes back to this month.
- The tray menu gained a "Calendar background opacity" submenu (100%–50%), applied and saved at once.

### Automated checks (2026-12-14)
- All 24 Rust unit tests pass: new tests for the popup position (below-right, flipping left at the right edge, flipping up at the bottom edge, pinned to the top when too tall), the editor position (right, or left when there's no room) and window titles.
- All 27 frontend unit tests pass: new tests for the date heading format and the day-change timer (23:59:30 → 31 s, at most 1 hour at other times).

### Real-app checks (2026-12-14, test folder)
- Dates with events show a dot: a yellow dot on the 24th, a white dot on today's (the 14th) red background;
- clicking a date opens the editor to the right of the calendar (the calendar's right edge + 10 px), with the title "2027 年 1 月 9 日的事件" (events on 9 January 2027) and the heading "1 月 9 日（六）" (Sat, 9 January) correct;
- pressing Enter in the title field saves at once: the event is written to `events.json` and appears in the list at the top, and the form clears back to "New event";
- the error log has no errors.
- The popup, deleting and the opacity menu need real mouse movement or the menu bar, which my tools can't do without disturbing your use of the computer, so they're left for you to confirm.

### Still to confirm in the real app
- After adding, changing or deleting an event, the calendar dot appears or disappears at once;
- the popup appears after about 0.3 s, stays on screen, and disappears when the mouse leaves; it also appears when DeskPebble isn't in front;
- the effect of each "Calendar background opacity" step;
- after changing the system time past midnight, the "today" highlight moves correctly.

## Appendix F: phase 3 results

### What was built
- 8 paper colors: yellow, green, pink, purple, blue, orange, gray, dark gray (dark gray has white text and light blue links); switched from "Paper color" in the right-click menu, with the current color checked.
- Right-click menu: Bold (⌘B), Set link… (⌘K), Remove link (shown only when the cursor or selection is on a link; right-clicking a link selects the whole link), Paper color, New note, Delete note….
- The ⌘K / Ctrl+K link box (a small input bar at the bottom of the note):
  - with text selected: makes the selected text a link;
  - with the cursor on a link: changes its address; clearing it and confirming removes the link;
  - with nothing selected: inserts a new link whose text is the address;
  - `https://` may be left out (`example.com` → `https://example.com`), and an email address becomes `mailto:`; `javascript:`, `file:` and all other kinds are rejected.
  - Enter confirms, Esc cancels, clicking back in the note closes it.
- Auto-links while typing: a URL becomes a link when you type a space or a line break after it, when pasted text contains it, or when the note loses focus.
- Clicking a link: opens it in the default browser (or mail program); Rust checks again that only http, https and mailto are opened.
- The tray menu gained a "Note background opacity" submenu, applied to all notes together.
- Added the `tauri-plugin-opener` plugin.

### Automated checks (2026-12-14)
- All 25 Rust unit tests pass: new link safety checks.
- All 29 frontend unit tests pass: new tests for URL detection while typing, and for parsing and rejecting input in the link box.

### Real-app checks (2026-12-14, test folder)
- Yellow, dark gray, blue and green papers display correctly; dark gray has white text and light blue links.
- Typing "看 https://deskpebble.test/x 後面文字" ("see …, then more text") in an empty note: on the space, the URL becomes a link, the cursor stays after the link, and the following text lands in the right place.
  - The first version had a bug: WebKit doesn't move the cursor when it splits a text node, so the following text ended up before the link. The cursor is now put back by hand.
- ⌘K at the end of the text with `example.com/k` → a link shown as `https://example.com/k`; text typed afterwards isn't merged into the link.
- Selecting the two characters "說明" ("help") and pressing ⌘K with `deskpebble.test/doc` → they become a link.
- Saved content: `看 https://deskpebble.test/x 後面文字https://example.com/k [說明](https://deskpebble.test/doc)`.

### Still to confirm in the real app
- The right-click menu: Bold, Set link, Remove link, Paper color (my tools can't drive the native right-click menu);
- clicking a link opens the default browser;
- the effect of each "Note background opacity" step.

## Appendix G: phase 4 results

### What was built
- "Start at login" (checked in the menu bar menu): macOS uses a LaunchAgent (`~/Library/LaunchAgents/DeskPebble.plist`), Windows the registry's Run key. It starts "the copy of DeskPebble that turned this option on", so turn it on from the DeskPebble in the Applications folder. Added the `tauri-plugin-autostart` plugin.
- "Hide all / Show all": one menu item whose text switches.
  - Show all also moves windows that are off screen back to the main screen (as in 4.4);
  - adding a note while hidden shows everything first;
  - opening DeskPebble again while hidden (for example from Applications or Spotlight) also shows everything;
  - the hidden state isn't saved; restarting the app always shows everything.
- Saving before quitting: already done in phase 1 (notes are told to save, then the app waits 0.3 s and quits).
- Installed to `/Applications/DeskPebble.app`, and now run from there (data files unchanged).

### Resource measurements (2026-12-14, calendar + 5 notes, after 1 minute idle, `scripts/measure-mem.sh deskpebble 60`)

| Item | Result | Target |
|---|---|---|
| Memory (9 processes together) | 92.2 MB (main program 22.1, GPU 12.5, 6 WebContent processes about 9 each, Networking 2.9) | ≤ 110 MB ✓ |
| CPU (60-second average) | 0.01% | ≤ 0.1% ✓ |
| Launch until 6 windows show | 1.79 s | ≤ 2 s ✓ |

### For you to confirm
- The Mac manual checklist in appendix A (items already confirmed in phases 0–3 can be gone through quickly);
- the menu bar: "Hide all / Show all", "Start at login" (after checking it, restart or log out and back in to confirm it starts automatically);
- 24 hours of running: run `scripts/measure-mem.sh` again the next day; memory shouldn't have grown noticeably.

### Later checks (2026-12-15)
- The menu items themselves (new note, lock position, hide all / show all, both opacity submenus, start at login, quit) work: you confirmed them through the calendar's right-click menu, which is built by the same code as the menu bar menu and runs the same handlers (phase 6). Still open: that DeskPebble really starts after logging in again.
- 24-hour run, started with the phase 6 build in `/Applications` and your real data (calendar, no notes), at 18:42; measured at 18:43 with `scripts/measure-mem.sh deskpebble 60`:

| Item | Start (2026-12-15 18:43) | After 24 hours |
|---|---|---|
| Memory (4 processes together) | 47.3 MB (main program 20.7, GPU 11.7, WebContent 12.1, Networking 2.8) | — |
| CPU (60-second average) | 0.01% | — |

  This run ended early: you restarted DeskPebble on 2026-12-16 at 05:31 (no error in the log, no crash report). It starts again after the note checks below.

### Note checks (2026-12-16, your real data, a test note)
- Passed: Bold from the right-click menu and ⌘B; typed URLs become links; "Remove link"; clicking a link opens the browser; "Paper color" (the current one checked); ⌘C/V/X/Z/A; pasting from a web page gives plain text; text typed just before "結束 DeskPebble" (Quit) is there after reopening. Saved content: `**粗體**`, bare URLs, the last typed line.
- Bug found and fixed: in the link box (from "Set link…" or ⌘K), Enter worked but clicking "確定" (OK) did nothing. In WebKit a clicked button does not take the focus, so the address field's focusout saw no new target and closed the box before the click arrived. Now a click in the box outside the field keeps the focus in the field (`src/note/main.ts`).
- With the fixed build: clicking "確定" makes the selected text a link, and "取消" closes the box without changes; "Delete note…" (Cancel keeps the note, confirming removes it); with "開機時啟動" (Start at login) checked, DeskPebble starts by itself after logging out and back in. All pass.

### 24-hour run (from 2026-12-16)
DeskPebble started at login at 05:46 (the build with the link box fix), with your real data: the calendar, no notes, no events. Measured with `scripts/measure-mem.sh deskpebble 60`, without restarting in between:

| Item | Start (2026-12-16 05:49) | After 29 hours (2026-12-17 11:05) |
|---|---|---|
| Memory | 52.7 MB, 4 processes (main program 27.0, GPU 10.7, WebContent 12.1, Networking 2.8) | 74.7 MB, 5 processes (main program 34.4, GPU 13.6, calendar WebContent 12.0, Networking 3.0, the new note's WebContent 11.8) |
| CPU (60-second average) | 0.00% | 0.00% |

- Not restarted (same process since 05:46:25), no error in the log. Within the targets: ≤ 110 MB, CPU ≈ 0%.
- Growth is not judged yet: you added a note at 01:08 (its own WebContent process, 11.8 MB, is expected), so the setup changed during the run. Without the note's process, the total rose by 10.2 MB: main program +7.4, GPU +2.9.
- Main program at 11:05 (`vmmap -summary`): 12.6 MB in use on the heap (73,439 allocations), 9.8 MB of it lost to fragmentation (44%), IOKit 7.8 MB. Freed memory that stays fragmented points to activity rather than a leak; a second run with the same setup tells them apart.

### Second 24-hour run (from 2026-12-17 11:05)
Same process, same setup (calendar + 1 note). Start: the "After 29 hours" column above. To compare: the total, and the main program's heap in use (12.6 MB) with `vmmap -summary <pid>`. Leaving DeskPebble idle (no new notes or events) gives the clearest result.

| Item | Start (2026-12-17 11:05) | After 24.7 hours (2026-12-18 11:45) |
|---|---|---|
| Memory (5 processes together) | 74.7 MB | 76.9 MB (main program 35.3, GPU 14.8, calendar WebContent 13.0, note WebContent 10.8, Networking 3.0) |
| Main program: heap in use | 12.6 MB (73,439 allocations) | 13.0 MB (76,362 allocations) |
| CPU (60-second average) | 0.00% | 0.00% |

- Same process since 2026-12-16 05:46:25; no data changed since 2026-12-17 01:08 (left idle); no error in the log.
- Result: passed. While idle the main program grew only 0.9 MB (heap in use +0.4 MB); the total moved by +2.2 MB, spread over the WebKit processes, one of which shrank by 1.0 MB, so it follows the system's memory pressure rather than a leak. The first run's larger growth came from use (a new note, menus).

### Four days of normal use (the same process, to 2026-12-20 16:37)
- After 4 days 11 hours: 78.9 MB for 5 processes (main program 38.0, GPU 13.1, WebContent 13.4 and 11.3, Networking 3.1), CPU 0.04%. That is 2.0 MB more than on 2026-12-18, within the targets.

## Appendix H: phase 5 results

### What was built
- `desktop/win.rs`:
  - tool-window style (`WS_EX_TOOLWINDOW`, with `WS_EX_APPWINDOW` removed): not in the taskbar or Alt+Tab;
  - the desktop window (Progman) as owner: Win+D and "Show desktop" don't hide the windows;
  - Win+D fallback: when the desktop comes to the front, minimized or hidden calendar and notes are shown again;
  - WebView2 low-memory mode: Low when unfocused, back to Normal on focus;
  - all Win32 calls run on the main thread.
- Rebuilding windows closed by accident (all platforms): a calendar or note window that closes while it isn't being deleted and the app isn't quitting is rebuilt from the data files after about 2 s. This mainly guards against Explorer restarting and taking the windows it owns with it.
- `--spike-no-desktop-owner`: sets no owner and relies only on the fallback for Win+D, to compare both approaches on Win10.
- High-DPI scaling: positions in physical pixels and sizes in logical pixels (as since phase 1); Tauri handles each screen's scaling by default; needs testing on Win10.
- `scripts/measure-mem.ps1`: sums the memory of the main program and all WebView2 child processes (Task Manager's "Memory (private working set)"); add `-Seconds 60` for an average CPU.
- `docs/windows-build.md`: steps to set up the Win10 build environment, get the code, build, test and report.
- New Windows-only dependencies `windows` 0.62 and `webview2-com` 0.39 (the same versions Tauri uses, so window handles and WebView2 types can be shared).

### Verification status
- On the Mac, all 25 Rust tests and 29 frontend tests pass; the Windows-only code isn't compiled on a Mac.
- This Mac's Rust comes from Homebrew, without rustup, so the Windows standard library can't be installed for type checking. Instead, every API used in `win.rs` has had its function signature checked against the locally downloaded sources of `windows` 0.62.2, `webview2-com` 0.39.1 and `tauri` 2.13.1.
- Your report (2026-12-18): DeskPebble builds on Windows 10 from `main` with no code changes, and everything in appendix B works. Memory with the calendar only: about 7 MB in Task Manager, which likely counts the main program without its WebView2 processes.
- Memory with `measure-mem.ps1` (the main program and all WebView2 processes together): below the 250 MB line, so nothing needs to be done (your report, 2026-12-18; the exact numbers were not recorded).

## Appendix I: full code review (2026-12-14)

After phases 0–5 were done, every Rust file, frontend file and script was checked, and these problems were fixed:

| Problem | Impact | Fix |
|---|---|---|
| Lock/unlock also set "resizable" on the event editor and the hover popup | After unlocking, the event editor could be resized | Applied only to the calendar and notes |
| On macOS, Ctrl+B and Ctrl+K were also treated as the bold and link shortcuts | They overrode the system's text keys (Ctrl+B moves the cursor left, Ctrl+K deletes to the end of the line) | macOS uses only Cmd, Windows only Ctrl |
| A pasted URL right before the cursor became a link only after typing a space or leaving the note | Didn't match "a pasted URL becomes a link automatically" | It becomes a link on paste |
| Rust errors went only to the console, invisible in release builds | Falling back to a backup for a broken data file, failed saves, failed window rebuilds and so on left no record; nothing to see in Win10 reports either | Written to `deskpebble.log` along with page errors |
| When copying the backup (`.bak`) failed, the save failed too, and kept failing every time after | Data stayed only in memory and was lost on quit | A backup failure is only logged; saving goes ahead (new unit test) |
| On Windows, when antivirus or indexing briefly holds the file, the rename during a save fails | The last changes before quitting could be lost | Retry the rename on failure, for up to 0.2 s |
| After Windows Explorer restarts, the windows lose their owner (the desktop window) | Win+D hides the calendar and notes again, until DeskPebble is restarted | When the desktop comes to the front, check and reset the owner |

Verification: all 26 Rust tests and 29 frontend tests pass; on macOS the real app confirmed launch, the error log and the shortcuts. The Windows-only code, again, could only have its signatures checked against the crate sources; it awaits a build and tests on Win10.

## Appendix J: phase 6 results

### What was built
- `window_manager.rs`: `create_note` puts a new note beside the calendar (`beside_calendar`, rules in 5.4). It reads the calendar window's position and size and the usable area and scale of the calendar's screen. The old placement in the middle of the main screen is kept for when there is no calendar window.
- `model.rs`: `EVENT_CATEGORIES`; `Event` and `EventInput` have an optional `category`; saving checks it. `events.json` is version 2, with an upgrade from version 1.
- `commands.rs`: `save_event` stores the category.
- `src/shared/categories.ts` (new): the 11 categories, with name, color and icon, in the fixed order; `dayCategories` (a day's categories, each once, in that order) and `badge` (the SVG markup).
- Calendar (`src/calendar/`): the corner badge and "+"; the dot only for days without categories.
- Hover popup (`src/tooltip/`): the badge in front of each event.
- Event editor (`src/editor/`): the category buttons and the badges in the day's list; the window is now 320 × 500 (was 320 × 430).
- Calendar menu (added after the check below): `tray.rs` builds the tray menu in `build_menu`, used for the tray icon and, anew for each right-click, by `show_calendar_menu`; the `show_calendar_menu` command in `commands.rs`; the calendar page stops the WebView's own menu and asks for this one. No unit test: the menu only exists in the running app.

### Automated checks (2026-12-15)
- 35 Rust tests pass (`cargo test`), 9 of them new: where a new note goes (right, left, below, above, staggering, screen edges, a second screen, Retina scale), the category check, and the upgrade of `events.json` from version 1 (in memory and through the real file, with the backup).
- 34 frontend tests pass (`npm test`), 5 of them new: the category ids match the Rust list, a day's categories and their order, finding a category, and every badge being a complete SVG.

### Real-app checks (2026-12-15, test folder)
- You confirmed that everything in the list below works in the test build.

### Checked by you (real app, test folder)
- New notes: beside the calendar; on the left when the calendar is at the right edge of the screen; below or above when neither side has room; staggered when you add several; never off the calendar's screen (also on a second screen, if you have one).
- Categories: choosing, changing and clearing a category in the event editor; the badge and "+" on the calendar; the badges in the hover popup; days with only uncategorized events keep the dot; the icons are readable at the calendar's default size.

### Real-app check of the calendar menu (2026-12-15, test folder)
- You confirmed: right-clicking the calendar shows the tray menu instead of "Reload", and its items work. "Reload" stays removed.

## Appendix K: phase 7 results

### What was built
- `model.rs`: `Event` and `EventInput` have `end_date` and `repeat`; saving checks them. `events.json` is version 3, with an upgrade from versions 1 and 2.
- `occurrences.rs` (new): the days each event shows on (`between`) and the overview's order (`overview`). Dates from a hand-edited file can't make it panic: such an event just doesn't show, but the overview still lists it, so it can be deleted.
- `commands.rs`: `list_events` returns occurrences; `list_all_events` (new); `open_editor` takes an event id.
- `popups.rs`: the overview window; the editor opens beside the overview for an event picked there; the editor is now 320 × 660.
- `tray.rs`: "事件總覽…" (Event overview…) in the menu, for both the tray icon and the calendar's right-click.
- Editor, calendar, popup (`src/editor/`, `src/calendar/`, `src/tooltip/`) and the new `src/overview/`; date ranges and spreading events over days in `src/shared/dates.ts`.
- `src-tauri/Info.plist` (new, found in the check below): declares the app as Traditional Chinese, so the system's date picker is in Chinese instead of English.

### Automated checks (2026-12-20)
- 49 Rust tests pass (`cargo test`), 13 of them new: the upgrade from version 2, the end date and repeat checks, occurrences (one day, ranges, yearly, over New Year, 29 February, odd values) and the overview's order.
- 37 frontend tests pass (`npm test`), 3 of them new: adding days, spreading events over days, the range texts.

### Real-app checks (2026-12-20, test folder, by the AI)
- A version 2 file opens with its events and is saved as version 3.
- 24–31 December added once: one record, a badge on all 8 days. Opened from 27 December, it keeps its start date. Made yearly, it also shows on 24–31 December 2027.
- A yearly event on 29 February 2024, entered while 27 December was open: after saving, the editor switches to that day.
- An end date before the start date is refused with a message; the date picker doesn't offer such days.
- The hover popup shows "12/24–12/31 · 每年"; a range over New Year marks both months.
- "事件總覽…" in the calendar's right-click menu opens the overview: sections, order, long titles cut off. Clicking an event opens it in the editor; a saved change shows in the list at once. The trash can asks, goes back after 3 seconds, and deletes on the second click. Esc closes the window.
- No errors in the log.
- After these checks, the overview's date column was changed to line up the titles; that was checked only in a still image of the page, not in the app.
- The final build, calendar only (`scripts/measure-mem.sh`, 45 s): 46.7 MB for 4 processes (main program 19.6, GPU 11.7, WebContent 12.4, Networking 2.9), CPU 0.02%. About the same as before phase 7 (47.3 MB on 2026-12-15).

### Review before the commit (2026-12-20)
- Fixed: on a day with four or more events, the editor's note box ran over the line that says what saving affects, and over the error line. Every part now keeps its height; the window is 660 high.
- Fixed: on a low screen (for example 1366 × 768 at 125%) the editor's buttons would have been off screen. The window is now made lower to fit, and its page scrolls. One new Rust test (50 in all). Checked in a test copy on a day with five events, and in one whose editor was made only 420 high to check the scrolling.
- The documents now build on the Windows and 24-hour results already on GitHub.

### For you to confirm
- Your report (2026-12-20): you tried the new build on macOS and found no problems. Windows is still open.
- The three features in your own DeskPebble, with your real mouse and the calendar on the desktop layer (the AI checked the menu with the calendar at the normal window level, `--spike-normal-level`).
- "事件總覽…" in the menu bar icon's menu.
- Windows: phase 7 is not built or tried there yet (v1 passed on 2026-12-18); the new items in appendix B.

## Appendix L: phase 8 results

### What was built
- `popups.rs`: the popup state (`Tooltip`) holds a hover popup or a toast (`PopupContent`), with one row of show numbers. `show_toast` puts the toast in the middle of the calling window (the editor or the overview), kept on the screen; `toast_done` hides it once its page has faded it out, with a fallback in Rust 3 s after the toast shows (counted from showing, not from the request, found in the review: the first toast waits for the popup window to be built, which can take over a second on Windows). Leaving the calendar, or opening the editor, hides only a hover popup (`hide_hover`), so a toast is not cut short; "隱藏全部" (Hide all) hides both (`hide_popup`).
- `commands.rs`: `save_event` and `delete_event` are now `async` (so a first toast can build the popup window without the Windows deadlock) and show 「已新增事件」, 「已儲存變更」 or 「已刪除事件」 after the change is saved; a toast that cannot show only goes to the log. `toast_done` (new command).
- `src/tooltip/`: the toast box (dark `rgba(20, 20, 20, 0.82)`, radius 12 px, our own inline SVG check mark in a circle, white text) and its 1.5 s CSS animation (1.2 s shown, 0.3 s fade); the page event is now `popup-show`. `src/shared/api.ts`: `PopupContent`, `toastDone`.

### Automated checks (2026-12-21)
- 54 Rust tests pass (`cargo test`), 4 of them new: centering on a window (also on a second, scaled screen on the left), kept on the screen for a window partly off it, leaving the calendar does not hide a toast, a late answer about an older show does nothing.
- 37 frontend tests pass (`npm test`); the TypeScript check passes.

### Real-app checks (2026-12-21, test copy and test folder, by the AI)
- First version (middle of the screen): the toast window showed at 900, 496, 120 × 88 pt, the middle of the 1920 × 1080 screen, for about 1.5 s. You then asked for the middle of the window instead.
- Adding an event (middle of the window): the editor was at 240, 60, 320 × 660; the toast showed at 340, 346, 120 × 88, so its middle is the editor's middle (400, 390). It was in front of the editor (the system's window order), for about 1.5 s, then was hidden. This first toast also built the popup window.
- Deleting in the editor (two clicks): the same place, in front of the editor, about 1.5 s; the event was gone from `events.json`.
- Saving with an empty title: only the error 「標題不能空白」, no toast.
- The AI could not take a picture of the toast itself (too short for its tools), so the look is for you to check. Nothing in the log.

### For you to confirm
- Your report (2026-12-21): you tried it on macOS and found no problems; merged into `main` (pull request #5). Windows is still open.
- The look of the toast.
- Deleting from the event overview (opened from the menu, which AI tools cannot open).
- Typing in the editor right after a save; hovering a date during a toast shows the hover popup normally.
- Windows: the new item in appendix B.

## Appendix M: second full code review (2026-12-22)

All Rust and frontend files, the configuration, the installer script and the helper scripts were read again. Fixed:

| Problem | Impact | Fix |
|---|---|---|
| macOS: Tauri's default app menu was active although it never shows | ⌘Q quit without saving a note's last half second of typing (seen in the test copy); ⌘H hid every window without the tray menu knowing | Our own menu (`tray::app_menu`): ⌘Q quits like "結束 DeskPebble"; no ⌘H; the editing keys and ⌘W stay |
| While unlocked, a double click on the drag strip maximized the window | The calendar filled the screen, and that size was saved (seen in the test copy) | `maximizable(false)` for the calendar and notes |
| "儲存" (Save) in the editor accepted a second click or Enter while the first save was running | A double click showed 「標題不能空白」 next to the success toast (seen); if the save was slow, it could add the event twice (from reading the code, not seen) | One save or delete at a time; the second click of a double click and a held Enter are ignored |
| A failed write still counted as saved | 「已新增事件」 showed, but the change was gone after a restart | `AppState::try_update`: the change is undone and the editor shows 「無法存檔，請再試一次」; for events and note text |
| After a failed save, a note emptied by the user was taken as already saved | The old text came back after a restart | A failed save is remembered as "nothing stored" and logged |
| A data file that could not be read for a moment (a virus scanner) was taken as broken; if it could not be renamed either, the older `.bak` was written over it | The changes of the last run could be lost | Reading is tried again for up to 0.2 s; a file that could not be kept is not overwritten at startup |
| Two threads could build the same window at once (a double click on a date); a date clicked while the editor was loading was missed | Two editors, or the editor showing the wrong day (from reading the code) | One window is built at a time (`window_manager::building`); the editor's page asks for its day once it has loaded (`editor_target`) |
| macOS: opening DeskPebble again while its windows were hidden did nothing | Appendix G says it shows everything; macOS tells the running copy instead of starting a second one, and that message was not handled | `RunEvent::Reopen` shows the windows |
| Windows: the Win+D backup held a lock while changing windows | If Windows called it again in the middle, DeskPebble would hang (from reading the code) | The lock is released first |
| A bare URL lost its closing ")" | Links such as `https://example.com/Mercury_(planet)` opened the wrong page | A ")" that closes a "(" of the URL is kept |
| Small ones | A year typed as "26" saved an event in the year 26; a long URL ran out of the hover popup; Ctrl+I and Ctrl+U in a note (Windows) showed styles that are not saved; a minimized window's place (Windows) could be saved | Refused with a message; wraps; ignored; not saved |

### Checks
- 58 Rust and 38 frontend tests pass (2 and 1 of them new); the TypeScript check passes; 200,000 random lines keep their text and bold through the note format.
- On macOS, in two test copies (before and after the fixes, with their own data folders): the double click on the drag strip, the double click on "儲存" (Save), and typing in a note and quitting at once from the app menu (the item behind ⌘Q). All three went wrong before and are right after. In the fixed copy also: a double click on a date opens one editor; with writing blocked, the editor keeps its form and shows the error, with no toast; `--quit` works.
- The Windows code was not built.

### For you to confirm
- macOS: "隱藏全部" (Hide all), then open DeskPebble from Applications: everything shows again.
- Hover a date whose event has a long URL in its note: it wraps inside the popup.
- ⌘C, ⌘V, ⌘X, ⌘Z and ⌘A in a note and in the editor, and ⌘W in the editor (the app menu is new).
- Windows: it builds; Win+D still leaves the calendar and notes in place; double-clicking the drag strip, or dragging a window to the top of the screen, does not maximize it.

### Follow-up: your three choices (2026-12-22)

The design is in section 7. Also fixed: while unlocked, the "固定位置" (Lock position) button covered the left part of the link box.
- 58 Rust and 42 frontend tests pass (4 new, for plain URLs); 200,000 random lines, now with plain URLs, keep their text, bold and links.
- Reading the changes again before the commit found two more problems, both fixed: closing the editor, or clicking another date, while a save was still running was forgotten (now done once the save has finished); a link right after a plain URL, or right after another URL and a full stop, was not a link any more after a restart (now written as `[text](url)`). Checked in a test copy: "儲存" (Save) and at once "關閉" (Close) saves and closes; moving an event to another day and deleting one still work.
- On macOS, in a test copy with its own data folder. Editor: with a title typed, another event in the list, the red close button and another date all showed the bar; Esc went back to the form; "儲存" (Save) saved and then showed the other date, and only then did the title change; a double click on "關閉" (Close) only opened the bar; "放棄" (Discard) closed without saving; with nothing changed, Esc closed at once. Notes: with writing blocked, the red line showed, and it went away with the next save; a URL whose link was removed (by emptying the link box) stayed plain after the note lost focus and after a restart, and was stored as `https\://…`; setting a link on it (⌘K) made it a link again.
- Not seen on screen: the text of the line for over 100,000 characters (same line, other reason), and "移除連結" (Remove link) in the note's right-click menu (it runs the same code as the emptied link box).

**Result (2026-12-22)**: you tried the macOS items of this appendix in the installed app and found no problems. The Windows items are still open.

**For you to confirm**: right-click a bare URL in a note → "移除連結" (Remove link), click another window: it stays plain text. ⌘W in the editor with text typed: the bar shows.

## Appendix N: phase 9 results

### What was built
- `src-tauri/src/holidays/`: `rules.rs` (the law and the table for 2026–2050), `source.rs` (fetching, reading, checking; `SITES` is the list of allowed sites, `Why` the two reasons to go online), `mod.rs` (which source counts for a year, when an update is due, the update itself, the text of the failure dialog). `data/` holds the official files as published; `data/test/` a Big5 file and the file list of data.gov.tw, for tests only.
- `holidays.json` and the `holidays` part of `settings.json`; commands `list_holidays` and `day_started`; event `holidays-changed`; the submenu "國定假日" (`tray.rs`), whose update item reads 「更新中…」 (updating) while one runs.
- Calendar: `src/shared/holidays.ts`, the lines and the red number in `calendar.css`. Popup: the holidays above the events.
- Release builds stop at the first panic, so an error while reading a fetched file cannot be caught: a test feeds 1,200 damaged files to the code that reads them, and none may crash it.
- Found on the way: the popup page could measure its content before its styles were loaded (only the first popup after a start; seen in the page renderer below, not in the app). It now waits for them.

### Automatic checks (2026-12-26)
- 79 Rust tests (20 new) and 46 frontend tests (4 new) pass; the TypeScript check passes. Two more Rust tests only run by hand: one fetches from the real sites, one prints all worked-out days.
- The rules in Rust against the script used for the plan, every day of 2026–2050 in both countries: the same, but for days that are free anyway (the script also marked the weekend day before 4 April) and 2042 (one make-up day instead of two for two holidays on one day). The tests found a mistake on the way: a make-up day too many when 4 April is both holidays and on a weekend.
- The real sites: both countries fetched in 2.5 s. With a dead connection: "no connection", as it should be.
- The Windows code was type-checked on the Mac, without errors or warnings (not built, not run).

### In the real app (2026-12-26, test copy with its own data folder, by the AI)
- Started on 26 December with no `holidays.json`: it fetched both countries by itself, stored the data as unconfirmed and did not use it. Started again on the same day: no second fetch.
- With a first fetch dated 19 December in the file: the fetch of 26 December was the same, so the data was used and 2027 marked as confirmed. With the first one on 20 December (an update day): no fetch, the next day for it is the 27th.
- Without a connection: the failure went to the log only, the day counts as tried, and the built-in data stays.
- Calendar only, idle: 48.3 MB for all processes, CPU 0.01%. Nothing in the log.
- The screen could not be photographed this time (the tool did not find the new test copy). Instead, the built pages were drawn by the system's WebKit, the engine the app uses, with the real holidays: the lines, the red number, the badge, the dot and today's circle at 190 × 180, and the popups with one country, both, an event, and 「（推算）」 look right.

### Confirmed by you on macOS (2026-12-26, test copy)
- You found everything all right: the lines and the popup on your desktop, the switches "台灣" (Taiwan) and "日本" (Japan), and "立即更新" (Update now).
- The test copy's data agrees: the switches were saved, and "立即更新" fetched both countries at 13:54. It logged no failed update, so the failure dialog did not come up in this trial; you asked the AI to test it.

### The failure dialog, tested by the AI at your request (2026-12-26)
- Native menus cannot be driven by the AI's tools, so a temporary build (not in the repo) of the committed code chose the menu item "立即更新" by itself 5 s after the start, through the same code as a click. Two more changes, for the test only: the dialog closed by itself after 18 s, and the text it was given went to the log.
- Without a connection: the system dialog "國定假日更新失敗" (Updating the holidays failed) came up at once and stayed until its time limit; both countries say 「連不上政府網站，或網站暫時故障。」 (the site cannot be reached, or is out of order), with the advice to try again later.
- With sites that answer something else (a moved page): both countries say that the government's data is different from before, with the advice that DeskPebble may need a new version.
- Both times `holidays.json` was the same afterwards, the calendar stayed open, and the test copy quit normally.
- The dialog was seen through the system's window list (its size and how long it stayed), not in a picture. In the real app it has no time limit.

### Still to confirm
- Windows: all of phase 9, "立即更新" first (it uses `System32\curl.exe`).

## Appendix O: third full code review (2026-12-27)

All Rust and frontend files, the configuration, the scripts and the documents were read again, phase 9 for the first time. Fixed:

| Problem | Impact | Fix |
|---|---|---|
| Windows: the window library (tao 0.38.0) writes all window styles again whenever a window is shown, hidden, locked or unlocked, so the tool-window style was gone as soon as a window first showed | Only the other settings (`skip_taskbar`, the desktop window as owner) kept the calendar and notes out of the taskbar and Alt+Tab. You saw nothing wrong on 2026-12-18 (from reading the code) | `make_tool_window` again after every show, lock and unlock, also for the hover popup |
| The screen for the hover popup and the toast was looked up by its usable area only | With two screens: for a date under the Dock or the taskbar, the popup could open on the other screen (from reading the code) | `pick_screen`: the whole screen counts, the one of the calendar (or of the window with the toast) first |
| macOS: a window was placed with the scale of the screen it was on, not of the one it goes to | With screens of different scales (say Retina and not), windows, editor and popup could open in the wrong place (from reading tao) | `desktop::move_window` |
| An update of the holidays by itself ran as soon as the calendar had loaded | Right after logging in there may be no network yet; the failure used up the day's only try, so a computer started every morning might never update | It waits 60 s first |
| The event overview said nothing when an event could not be deleted | The event just stayed in the list | A red line at the bottom with the reason |
| Small ones | A date with an extra part (`2027/x/1/1`) in Japan's file was accepted; outdated comments; six warnings of the code checker (clippy) | Refused; corrected; none left |

Known limit: `notes.json` and `settings.json` do not say which screen a position belongs to. On macOS with screens of different scales, a saved position can fit two screens; the main one is then taken, as before.

Documents: this plan's status, command table, data files, menu and checklists brought up to date; the copy of the source layout replaced by a link; the weekdays in the calendar drawings corrected (14 December 2026 is a Monday); doc/handoff.md cut to about half.

### Checks (2026-12-27)
- 83 Rust tests (4 new: the screen of the popup, the scale of a window's screen) and 46 frontend tests pass; the TypeScript check and clippy have nothing to say. The Windows code was type-checked on the Mac without errors or warnings (not built, not run).
- The table of lunar dates, Tomb Sweeping Day and equinoxes was calculated again in another way: all the same, but for Lunar New Year 2027 and 2030, where the system's Chinese calendar is a day off (new moon close to midnight; 6 February 2027 is in the official file).
- In a test copy with its own data folder, by the AI (this time it could take pictures of the windows): the calendar and a note opened where they were saved, and a note saved off the screen came back; the editor opened 10 px right of the calendar; with writing blocked, "刪除" (Delete) kept the event and showed the error; with writing possible, the toast showed exactly in the middle of the editor. With no `holidays.json`, both countries were fetched about a minute after the start, not at once.
- The hover popup, with the calendar at the very bottom of the screen: for three dates it opened at the middle of the date and ended exactly at the top of the Dock. This was a throwaway copy whose calendar page hovers the dates by itself, with the same Rust code; not a real mouse.
- The overview's red line: the built page, drawn by the system's WebKit with a delete that fails. It shows the reason, the event stays, and the next click on a trash can hides it. Not seen in the app, since only the native menu opens the overview.
- Your installed DeskPebble updated by itself on 2026-12-27: the second fetch was the same as the first one, so the official 2027 data of both countries is in use.

### For you to confirm
- macOS: rest the mouse on a date with an event or a holiday: the popup opens beside it, as before.
- With two screens (either system): the popup and the toast open on the calendar's screen, also with the calendar at the very bottom; after a restart every window is where it was.
- Windows: appendix B, above all the taskbar and Alt+Tab after locking, unlocking, "隱藏全部" (Hide all) and "顯示全部" (Show all).

## Appendix P: phase 10 results (2026-12-30)

### Automatic checks
- 113 Rust tests (30 new) and 52 frontend tests (6 new) pass; the TypeScript check and clippy have nothing to say. The Windows code was type-checked on the Mac without errors or warnings (not built, not run).
- The encrypted file: a file made with other tools (Python for the key, Node for AES) opens; a change of any single byte, any shorter length, too few or too many rounds, and a wrong password are all refused.
- An independent implementation of the same format wrote a file, DeskPebble merged it and exported the result, and the other side read that back: every event and note the same.
- Failed writes: with one of the three files impossible to write, nothing changes, in memory or on disk, and the earlier undo stays.

### In the real app (test copies with their own data folder, by the AI)
- Export: too short a password, going back from the save dialog, saving, the toast.
- Import: a wrong password, the summary (5 events and 2 notes to add, 1 event to update: right), merging, the overview and the calendar afterwards, new notes beside the calendar.
- Undo after a restart: events, notes and settings as before the import; the added notes' windows closed.
- Replacing was tried in a throwaway copy that calls the same Rust code by itself, since the AI's tool cannot type into a password field of the window in front: refused with the event editor open; with everything hidden, the windows came back; the opacities and the holiday switch changed, the calendar's place did not; an open note showed its new text and color at once, and its old ones after the undo.
- Monthly events: "每月" (every month) and "每年" (every year) in the editor; one on 31 December shows on 28 February.
- A list in a note, edited in the app: the marks were saved unchanged.
- Changed after seeing it: the window is higher (380), so nothing scrolls; after an import the focus stays on this window; a wrong password is selected, ready to type over.
- Memory: calendar and 5 notes, idle: 104.4 MB for all processes, CPU 0.02%. The build of phase 9 on the same day, same notes: 101.7 MB; the difference is in the system's graphics process.

### Tried by you (2026-12-30, macOS)
You used the test copy with its own data folder and reported no problems. The files it left show an export, "取代全部" (Replace everything) and the undo, which brought the events back.

### Still open
Not visible in those files, so not counted as confirmed:
- Merging, and importing a file made on another device.
- Monthly events.
- After a wrong password, the field is selected, ready to type over (changed late; not seen working by the AI).
- After an import with other opacities or holiday switches: the check marks in the menu.

Not tried by anyone:
- A file exported here, opened on a real other device (so far only by a program that reads the same format).
- Windows: appendix B.
