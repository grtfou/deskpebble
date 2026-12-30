# How to use DeskPebble

English | [繁體中文](using.zh-TW.md)

This guide shows you how to use DeskPebble.

Don't have DeskPebble yet? First follow [Build on a Mac](build-mac.md) or [Build on Windows 10](build-windows.md) to make it.

## Contents

1. [Open DeskPebble](#1-open-deskpebble)
2. [Find the DeskPebble icon](#2-find-the-deskpebble-icon)
3. [Move, resize and lock](#3-move-resize-and-lock)
4. [Read the calendar](#4-read-the-calendar)
5. [Write down events](#5-write-down-events)
6. [Write notes](#6-write-notes)
7. [Make the background see-through](#7-make-the-background-see-through)
8. [Hide everything for a while](#8-hide-everything-for-a-while)
9. [Open automatically at startup](#9-open-automatically-at-startup)
10. [Quit DeskPebble](#10-quit-deskpebble)
11. [Back up and move your data](#11-back-up-and-move-your-data)
12. [Where your data is kept](#12-where-your-data-is-kept)
13. [Not available yet](#13-not-available-yet)

---

## 1. Open DeskPebble

- **Mac**: open the Applications folder and double-click **DeskPebble**.
- **Windows**: click Start in the bottom-left corner, find **DeskPebble** and click it. If you [use it without installing](build-windows.md#use-deskpebble-without-installing), double-click **deskpebble** in the folder where you put it (such as `C:\DeskPebble`).

The first time you open it, a dark calendar appears in the top-left corner of the screen.

> **Tips**
> - DeskPebble is a small tool that lives on the desktop, so it has no icon in the Mac Dock or the Windows taskbar. This is normal.
> - Only one DeskPebble can run at a time. Opening it again while it is running does not start a second one.

## 2. Find the DeskPebble icon

Most features are in the menu of the small DeskPebble icon.

- **Mac**: on the right side of the bar at the very top of the screen (the menu bar).
- **Windows**: in the bottom-right corner of the screen, next to the clock. If you can't find it, click the small "**^**" arrow there: the icon may be hidden inside. You can drag it out so it is easier to find next time.

Click the icon and this menu appears (the app shows the Chinese labels; the English meaning is on the right):

```
新增便條                    New note
事件總覽…                  Event overview…
──────────────────
鎖定位置                    Lock position
隱藏全部                    Hide all
日曆背景不透明度  ▸          Calendar background opacity
便條背景不透明度  ▸          Note background opacity
國定假日  ▸                  Public holidays
──────────────────
匯出與匯入…                Export and import…
About                       Name, version and build date
開機時啟動                  Start at login
結束 DeskPebble             Quit DeskPebble
```

You can also **right-click the calendar** to get the same menu, without "About".

"About" shows the DeskPebble icon, the app's name, its version and the day it was built.

## 3. Move, resize and lock

The calendar and the notes have two states:

| State | What it looks like | What you can do |
|---|---|---|
| **Unlocked** | A dashed border around the window, and a "🔒 固定位置" (Lock position) button in the bottom-left corner | Move and resize |
| **Locked** | No dashed border | You can't move or resize, but you can still click dates and write notes |

When you first open it, it is **unlocked**.

**Move a window**

1. Point the mouse at the **strip along the top** of the window.
2. Hold down the left mouse button and drag to where you want it.
3. Let go of the mouse button.

**Resize**

1. Point the mouse at the **bottom-right corner** of the window.
2. Hold down the left mouse button and drag: the window grows or shrinks. The calendar's text grows and shrinks with it.

**Lock**

Click "**🔒 固定位置**" (Lock position) in the bottom-left corner of a window. All the calendars and notes lock together.

**Unlock**

Click the icon, then click "**鎖定位置**" (Lock position) to remove the check mark in front of it.

> **Tip**: when you add a note, DeskPebble unlocks automatically, so you can first put the new note where you want it. When it's in place, remember to click "🔒 固定位置" again.

DeskPebble remembers where each window is and how big it is, so next time it opens in the same place. If you unplug an external screen, the windows that were on it move back to the main screen by themselves the next time you open DeskPebble (or click "Show all").

## 4. Read the calendar

```
┌────────────────────────────────┐
│  ‹      2026 年 12 月       ›  │
│     日  一  二  三  四  五  六 │
│ 49  29  30   1   2   3   4   5 │
│ 50   6   7   8   9  10  11  12 │
│ 51  13 (14) 15  16• 17  18  19 │   ( ) = today   • = has events
│ 52  20  21  22  23  24• 25  26 │
│  1  27  28  29  30  31   1   2 │
│  2   3   4   5   6   7   8   9 │
└────────────────────────────────┘
```

- Click **‹** for the previous month and **›** for the next month.
- Click "**2026 年 12 月**" (December 2026) in the middle to go back to this month.
- **Today's** date has a round colored background.
- The **Sunday** column (日) has red text.
- The small numbers on the far left are **week numbers**: the week that holds 1 January is week 1.
- Dates from the previous and next month are lighter. You can click them too.
- **Dates with events** have a small mark. Rest the mouse on one for a moment, and that day's events pop up next to it.
  - If the events have no category, the mark is a small dot under the date.
  - If an event has a category, a small round badge of that category sits in the top-right corner of the date. A "**+**" under the badge means the day also has events of other categories; rest the mouse there to see them all.
- **Public holidays** of Taiwan and Japan have a line under the date (next part).

### Public holidays

The calendar marks the days off of Taiwan and Japan:

| Mark | Meaning |
|---|---|
| Red line and a red date | A day off in Taiwan, make-up days (補假) included |
| Blue line | A holiday in Japan |
| A line half red, half blue | Both |

- Rest the mouse on the date to see the name of the holiday.
- **（推算）** (worked out) behind a name means: the government has not announced that year yet, so DeskPebble worked the day out from the law. It may still change. This goes up to 2050.
- **Show only one country, or none**: click the icon → "**國定假日**" (Public holidays), then click "**台灣**" (Taiwan) or "**日本**" (Japan) to turn it off or on.

**Updating the holidays**

- DeskPebble gets next year's holidays by itself, from the governments' websites, on a few days in November and December.
- To do it now: click the icon → "**國定假日**" → "**立即更新**" (Update now). A message on the calendar tells you when it is done.
- If a window "**國定假日更新失敗**" (Updating the holidays failed) appears, it says why:
  - The website can't be reached: check your internet connection and try again later.
  - The government's data looks different from before: DeskPebble probably needs a new version. Tell the person who looks after your DeskPebble what the window says.
  - Either way, the calendar keeps the holidays it had.

## 5. Write down events

**Add an event**

1. **Click a date** on the calendar. A small window opens next to it, titled with the date, such as "2026 年 12 月 14 日的事件" (events on 14 December 2026).
2. Fill in:
   - **Title** (required): for example "Hand in art homework".
   - **Start date** ("開始日"): already filled in with the date you clicked.
   - **Multi-day** and **repeating** events: see below.
   - **Time** (optional): leave it empty for "all day".
   - **Category** (optional): click one of the small buttons, such as "旅行" (travel) with a plane, or "醫療" (medical) with a cross. "無" (none) means no category.
   - **Note** (optional): if you want to write more, it can be several lines.
3. Click "**儲存**" (Save), or press **Enter** on the keyboard.

> **Tip**: pressing Enter in the "Note" box starts a new line instead of saving. Click the "儲存" (Save) button then.

**An event that lasts several days** (a holiday, a trip)

1. Click the first day, for example 24 December, and write the title.
2. Tick "**連續事件**" (Multi-day event) and choose the last day in "結束日" (End date), for example 31 December.
3. Click "**儲存**" (Save). Every day from 24 to 31 December now has the mark.

If you fill in a time, it counts for each of the days.

**An event that comes back every month or every year** (paying a bill, a birthday)

1. Tick "**循環事件**" (Repeating event).
2. Choose "**每月**" (every month) or "**每年**" (every year) next to it.
3. Click "**儲存**" (Save).

From that day on, the event is there every month, or every year, on the same day. When a month has no such day, it shows on the month's last day: the 31st becomes 30 April, and 29 February becomes 28 February.

You can also tick "連續事件" (Multi-day event), for something that lasts several days each time. Then it can't last longer than a month, or a year.

> **Note**: such an event is **one** event. Changing or deleting it on any of its days, in any month or year, changes or deletes **all** of it.

**Change an event**

The top of the small window lists all of that day's events. Click the one you want to change, change it, then click "**儲存**" (Save).

**Add another event on the same day**

Click "**＋ 新增事件**" (+ New event).

**Delete an event**

1. Click the event you want to delete.
2. Click "**刪除**" (Delete). The button changes to "**確定刪除？**" (Really delete?).
3. Click it again within 3 seconds, and the event is deleted.

A deleted event **can't be brought back**, so think before you click.

After you add, change or delete an event, a short message appears in the middle of that window for about a second: 「已新增事件」 (Event added), 「已儲存變更」 (Changes saved) or 「已刪除事件」 (Event deleted). It disappears by itself, and you can keep clicking behind it.

**See all events at once**

1. **Right-click the calendar** and choose "**事件總覽…**" (Event overview…). A window lists every event with its date and title:
   - monthly events are at the top, then the yearly ones, from January to December;
   - the others are below, the latest end date first.
2. Click an event to open it and change it.
3. To delete one, click the **trash can** on its right. It changes to "**確定刪除？**" (Really delete?); click it again within 3 seconds. If it can't be deleted, a red line at the bottom says why.

New events are added on the calendar, not here. Press **Esc** to close the window.

**Close the small window**

Click "**關閉**" (Close), or press **Esc** in the top-left corner of the keyboard.

If you typed something and haven't saved it, the bottom of the window asks first: "**儲存**" (Save), "**放棄**" (Discard) or "**繼續編輯**" (Keep editing). It asks the same when you click another date or event.

## 6. Write notes

**Add a note**

Click the icon, then click "**新增便條**" (New note). A yellow note appears right next to the calendar (on its left if there is no room on the right, or below or above it). If you add several, each new one sits a little lower, so they don't cover each other completely. Just start typing.

Notes **save automatically**. You don't need to click save. If a note can't be saved (for example, it is longer than 100,000 characters), a red line at the bottom says why.

**Make words bold**

1. Select (highlight) the words with the mouse.
2. Press the shortcut:
   - **Mac**: ⌘ Command + B
   - **Windows**: Ctrl + B

Select bold words and press it again to make them normal.

> **Tip**: notes have no title field. If you want a title, make the first line bold.

**Add web links**

- Type a web address that starts with `http://` or `https://`, then press Space or Enter: the address becomes a link.
- A pasted web address becomes a link right away.
- To turn some words into a link:
  1. Select the words.
  2. Press **⌘ Command + K** (Mac) or **Ctrl + K** (Windows).
  3. Type the address (for example `example.com`; you can leave out the `https://` at the front).
  4. Click "**確定**" (OK) or press Enter.

**Open a link**

Just click the link, and it opens in your browser.

**Change the words inside a link**

Clicking a link opens the web page, so first click just next to the link, then use the arrow keys to move the cursor into it, and type.

**Right-click menu**

Right-click a note to see these choices:

- 粗體 (Bold)
- 設定連結… (Set link…)
- 移除連結 (Remove link; only shown when the cursor is on a link). A web address then stays plain text; to make it a link again, use "設定連結…" (Set link…)
- 紙張顏色 (Paper color)
- 新增便條 (New note)
- 刪除便條… (Delete note…)

> Mac trackpad: click with two fingers together to right-click.

**Change the paper color**

Right-click → "**紙張顏色**" (Paper color) → pick a color: yellow, green, pink, purple, blue, orange, gray, dark gray.

**Delete a note**

Right-click → "**刪除便條…**" (Delete note…) → click "**刪除**" (Delete).

A deleted note **can't be brought back**, so think before you click.

## 7. Make the background see-through

1. Click the icon.
2. Choose "**日曆背景不透明度**" (Calendar background opacity) or "**便條背景不透明度**" (Note background opacity).
3. Pick a number: 100% (not see-through), 90%, 80%, 70%, 60%, 50%.

The smaller the number, the more see-through the background, and the more of your wallpaper shows behind it. Only the background changes; the text stays just as clear.

## 8. Hide everything for a while

Click the icon → "**隱藏全部**" (Hide all), and the calendar and notes all hide.

To bring them back: click the icon → "**顯示全部**" (Show all).

## 9. Open automatically at startup

Click the icon → "**開機時啟動**" (Start at login). When a check mark appears in front of it, you're done. Click it again to turn it off.

> **Mac tip**: open DeskPebble from the Applications folder first, then turn on this option. When the computer starts, the DeskPebble that opens is "the copy that turned this option on".

> **Windows tip**: if you use DeskPebble without installing and later move it to another folder, open it from the new place and click this option twice (off, then on again).

## 10. Quit DeskPebble

Click the icon → "**結束 DeskPebble**" (Quit DeskPebble).

DeskPebble saves your notes first, then quits.

## 11. Back up and move your data

You can put all your events, notes and settings into **one file**. Keep it as a backup, or take it to another device. The file is locked with a password, so nobody can read it without that password.

Click the icon (or right-click the calendar) → "**匯出與匯入…**" (Export and import…). A small window opens.

**Make a file (export)**

1. Click "**匯出資料…**" (Export…).
2. Type a password of at least 12 characters, twice.
3. Click "**匯出…**" (Export…) and choose where to keep the file. Its name ends in `.dpbackup`.

> **Remember the password.** If you forget it, nobody can open the file any more, not even DeskPebble.

**Use a file (import)**

1. Click "**選擇檔案…**" (Choose a file…) and pick the `.dpbackup` file.
2. Type the password you chose when you made it, and click "**開啟**" (Open).
3. DeskPebble shows what is in the file. Choose one:
   - "**合併**" (Merge): adds what you don't have here. If both have the same event or note, the one changed last stays. Nothing here is deleted.
   - "**取代全部**" (Replace everything): deletes all events and notes here and puts those of the file in their place, with its opacity and holiday switches. Click it a second time within 3 seconds to confirm.

The calendar stays where it is either way. New notes appear where they were, or beside the calendar.

> **Tip**: something you typed by hand on two devices counts as two different things, so after merging you see it twice. Delete one of them.

**Changed your mind? (undo)**

After an import, the same window has a "**復原上次匯入**" (Undo the last import) button. It brings back everything as it was before that import. What you added or changed after the import is lost too, so use it soon. It works once.

## 12. Where your data is kept

Events, notes and settings are all kept on your own computer. **Nothing is uploaded to the internet.**

DeskPebble goes online for one thing only: to download the lists of public holidays from the websites of the governments of Taiwan and Japan ([section 4](#public-holidays)). It sends nothing about you.

| Computer | Folder |
|---|---|
| Mac | `~/Library/Application Support/com.deskpebble.desktop/` |
| Windows | `%APPDATA%\com.deskpebble.desktop\` |

The folder holds these files:

| File | What's inside |
|---|---|
| `events.json` | Events |
| `notes.json` | Notes |
| `settings.json` | Window positions, opacity, whether it is locked, whose holidays are shown |
| `holidays.json` | Public holidays downloaded from the governments |
| `before-import.json` | Your data from before the last import (section 11), for undoing it |
| `*.json.bak` | Backups DeskPebble makes by itself |

**Open this folder**

- **Mac**:
  1. Click the desktop so Finder is in front.
  2. In the menu at the top, choose Go → Go to Folder… (or press ⇧ Shift + ⌘ Command + G).
  3. Paste `~/Library/Application Support/com.deskpebble.desktop/` and press Enter.
- **Windows**:
  1. Press **Win + R** (Win is the key with the Windows logo).
  2. Paste `%APPDATA%\com.deskpebble.desktop` and press Enter.

> DeskPebble makes this folder by itself the first time it opens. If you haven't added or moved anything yet, some of these files may not be there. This is normal.

**Copy the folder yourself**

The export in [section 11](#11-back-up-and-move-your-data) is the easier way to make a backup. You can also copy the folder. The copy is not locked with a password.

1. Quit DeskPebble first (section 10).
2. Copy the whole folder to a USB drive or another safe place.

**Put a copied folder back**

1. Quit DeskPebble first.
2. Copy the backed-up files back into the folder above (if the folder doesn't exist, create it yourself, with exactly the same name).
3. Open DeskPebble again.

## 13. Not available yet

These features don't exist yet:

- Events that repeat automatically every week (every month and every year work)
- Pop-up reminders when the time comes
- Syncing your data between two devices by itself (you can move it with a file, section 11)
- The lunar calendar
- Italic, underline, bulleted lists and check boxes in notes. Lists that come with an imported note look like `- [ ] milk` (not done) or `- [x] milk` (done)
