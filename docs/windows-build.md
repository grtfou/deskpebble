# DeskPebble: build and test on Windows 10

English | [繁體中文](windows-build.zh-TW.md)

The Windows-only code (`src-tauri/src/desktop/win.rs`) can only be type-checked on a Mac, not built or tested. Follow the steps below to build and test it on the Win10 work PC. If you get compile errors, just paste me the full error message.

If this is your first build on Windows, the [beginner guide](guide/build-windows.md) explains every step in detail, with common errors. This document is the short version for developers, plus the full test checklist.

## 1. Install the build environment (only once)

1. **Visual Studio Build Tools** (2022 or later, https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   - During installation, check "Desktop development with C++".
   - Keep the default MSVC and Windows SDK in the list on the right.
2. **Rust** (https://rustup.rs): download `rustup-init.exe` and use all the default options (MSVC toolchain).
3. **Node.js 24 LTS** (https://nodejs.org): the frontend tests run TypeScript directly, which needs 24 or later.
4. **Git for Windows** (if it isn't installed yet).
5. **WebView2 Runtime**: Win10 usually has it already (an item with WebView2 in its name under "Settings → Apps"). If not, that's fine: the installer downloads it automatically.

After installing, open a new Command Prompt and check the versions:

```
rustc --version
node --version
```

## 2. Get the code

The `main` branch has everything. Clone it and build directly, no need to switch branches:

```
git clone https://github.com/grtfou/deskpebble.git
cd deskpebble
```

To update to the latest version later, run `git pull` in the `deskpebble` folder.

## 3. Build

In the project folder, run in order:

```
npm ci
npm test
cd src-tauri
cargo test
cd ..
npm run tauri build -- --bundles nsis
```

- The first build takes a few minutes.
- Installer: `src-tauri\target\release\bundle\nsis\DeskPebble_0.5.0_x64-setup.exe`.
- Installing over a running DeskPebble is fine: the installer quits it first. Only if the running copy is from before 2026-12-22, quit it from its menu yourself ("結束 DeskPebble", Quit DeskPebble), or the new copy may hang on the first click on a date.
- Over an older version number (such as 0.1.0), the installer first shows a page with "Uninstall before installing" chosen. Choose "Do not uninstall": uninstalling turns "開機時啟動" (Start at login) off, and its box for deleting the application data would delete the events and notes.

### Without installing

To get only the program, with no installer, replace the last command with:

```
npm run tauri build -- --no-bundle
```

- Result: `src-tauri\target\release\deskpebble.exe`. It is one file that needs nothing next to it. Copy it to a folder of its own (such as `C:\DeskPebble`) and run it there: the next build can't replace a copy that is running.
- It is the same program as the installed one and uses the same data (section 5), which it creates on the first launch. Only one of the two can run at a time.
- To update: quit DeskPebble from its menu, build, copy the new file over the old one.
- What the installer would have done is up to you: WebView2 must already be there; no Start menu entry; no uninstaller (turn "開機時啟動", Start at login, off before deleting the file).
- "開機時啟動" (Start at login) stores the full path of the program: after moving it, turn the option off and on again.
- Step by step, with switching from the installed version: [beginner guide](guide/build-windows.md#use-deskpebble-without-installing).

## 4. Test

- Go through the plan's **appendix B** item by item.
- Use a test folder first, so your real data isn't affected:

  ```
  src-tauri\target\release\deskpebble.exe --data-dir=C:\Temp\deskpebble-test
  ```

- **Memory**: open the calendar and 5 notes, leave them idle for 1 minute, then run:

  ```
  powershell -ExecutionPolicy Bypass -File scripts\measure-mem.ps1 -Seconds 60
  ```

  - When the notes and the calendar are not in use, DeskPebble asks WebView2 to use less memory. To compare, restart with `--spike-normal-memory` and measure again.
- **Debug flags**:
  - `--spike-normal-level`: don't apply the desktop-layer settings (tool-window style, desktop owner), to tell whether a problem comes from the desktop layer.
  - `--spike-no-desktop-owner`: keep the tool-window style, but don't make the desktop window the owner; Win+D is then handled only by the fallback that "shows the windows again when the desktop comes to the front".
  - `--spike-debug`: show mouse events on the windows.

## 5. File locations

| What | Where |
|---|---|
| Data files (events, notes, settings, fetched holidays) | `%APPDATA%\com.deskpebble.desktop\` |
| Error log (errors from the pages and the app itself) | `%LOCALAPPDATA%\com.deskpebble.desktop\logs\deskpebble.log` |
| Start at login | DeskPebble under the registry key `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` |

## 6. Report

Please send me these results (text or screenshots are both fine):

1. Whether the build succeeded; if it failed, the full error message.
2. The result of each item in appendix B, especially:
   - after pressing Win+D and the "Show desktop" button at the far right of the taskbar, whether the calendar and notes are still there;
   - whether any DeskPebble window shows up in the taskbar or Alt+Tab;
   - at 100% / 125% / 150% display scaling, whether positions and sizes are correct;
   - after restarting "Windows Explorer" (Task Manager → Windows Explorer → Restart), whether the calendar and notes are still there (if they disappeared, they come back by themselves within about 2 seconds); then press Win+D once more and check that the windows are still there;
   - if Win+D has problems, or DeskPebble freezes along with a frozen Explorer, try again with `--spike-no-desktop-owner` and compare the two approaches.
3. The output of `measure-mem.ps1` (once with and once without `--spike-normal-memory`).
4. The contents of the error log (if there is anything).
