# Build DeskPebble on Windows 10

English | [繁體中文](build-windows.zh-TW.md)

This guide takes you step by step through making DeskPebble on Windows 10.

"Building" means turning the code (text written for people to read) into a program the computer can run directly. Follow along, and at the end you'll have a DeskPebble **installer**: double-click it to install DeskPebble on your computer. If you'd rather not install anything, you can also make just the program file and open it directly: see "[Use DeskPebble without installing](#use-deskpebble-without-installing)".

> **Note**: the first version of DeskPebble works on Windows 10, but the newest features have not been tried there yet. If you run into problems building or using it, report them as described in "[If something goes wrong](#if-something-goes-wrong)" at the end. If you'd like to help with full testing, see the [Windows test checklist](../windows-build.md).

## Contents

- [Before you start](#before-you-start)
- [Step 1: Install the C++ build tools](#step-1-install-the-c-build-tools)
- [Step 2: Install Rust](#step-2-install-rust)
- [Step 3: Install Node.js](#step-3-install-nodejs)
- [Step 4: Install Git](#step-4-install-git)
- [Step 5: Open Command Prompt and check the tools](#step-5-open-command-prompt-and-check-the-tools)
- [Step 6: Download the DeskPebble code](#step-6-download-the-deskpebble-code)
- [Step 7: Download the packages DeskPebble needs](#step-7-download-the-packages-deskpebble-needs)
- [Step 8: Check that the code works (optional)](#step-8-check-that-the-code-works-optional)
- [Step 9: Build](#step-9-build)
- [Step 10: Install DeskPebble](#step-10-install-deskpebble)
- [Use DeskPebble without installing](#use-deskpebble-without-installing)
- [Updating to a new version later](#updating-to-a-new-version-later)
- [If something goes wrong](#if-something-goes-wrong)

---

## Before you start

**You need:**

- A Windows 10 (64-bit) computer, version 1803 or later.
  - To check the version: press **Win + R** (Win is the key with the Windows logo), type `winver` and press Enter. The window that pops up says something like "Version 22H2".
- An internet connection.
- About **15 GB** of free disk space (the C++ build tools are big).
- Permission to install software. When "Do you want to allow this app to make changes to your device?" pops up during installs, you need to be able to click "**Yes**".
- About **1–2 hours**. Most of that time is waiting for downloads and installs.

> **Work computers**: before installing anything, make sure your company allows you to install these tools.

**A few words first:**

| Word | Meaning |
|---|---|
| Command Prompt | A program that comes with Windows. You type in it to tell the computer what to do. |
| Command | A line you type in Command Prompt, for example `node --version`. |
| Run a command | Paste the command into Command Prompt, then press **Enter**. |
| Folder | A folder in File Explorer. |

**How to "run a command":**

1. In this guide, select the command in a gray box with the mouse and press **Ctrl + C** to copy it.
   (When reading this guide on GitHub, you can also click the copy button in the top-right corner of the gray box.)
2. Click the Command Prompt window and press **Ctrl + V** to paste (right-clicking inside the window also pastes).
3. Press **Enter**.
4. Wait until it finishes. Finished means a new line like `C:\dev\deskpebble>`, ending with `>`, appears at the bottom.

> **Tip**: paste only one command at a time. Wait until one finishes before pasting the next.

---

## Step 1: Install the C++ build tools

On Windows, Rust needs Microsoft's free C++ build tools (Visual Studio Build Tools) to make programs. This is the biggest and longest step.

1. Open <https://visualstudio.microsoft.com/visual-cpp-build-tools/> in your browser.
2. Click "**Download Build Tools**".
3. Open the downloaded file (named something like `vs_BuildTools.exe`). When "Do you want to allow this app to make changes to your device?" pops up, click "**Yes**".
4. Click "**Continue**" and wait a moment. The "Visual Studio Installer" window appears.
5. On the "**Workloads**" tab, check "**Desktop development with C++**".
6. **Don't change** the "Installation details" on the right; keep the items that are already checked.
7. Click "**Install**" in the bottom-right corner.
8. Wait for it to download and install. This takes about 20–60 minutes.
9. When it's done, if it asks you to restart the computer, restart it.

---

## Step 2: Install Rust

Rust is the programming language of DeskPebble's main program.

1. Open <https://rustup.rs> in your browser.
2. Click "**rustup-init.exe (64-bit)**" to download it.
3. Open the downloaded `rustup-init.exe`. A black window appears.
4. Find these lines in the text on screen:

   ```
   default host triple: x86_64-pc-windows-msvc
   ...
   1) Proceed with standard installation (default - just press enter)
   2) Customize installation
   3) Cancel installation
   >
   ```

   Check that the `default host triple` line ends with **msvc**, then just press **Enter**, which means "install the standard way".
5. Wait for it to download and install. When you see `Rust is installed now. Great!`, press **Enter** once more and the window closes.

> **Tip**: if the screen starts with `Rust Visual C++ prerequisites`, step 1 didn't install properly. Click the **X** in the top-right corner to close the window, redo step 1, then come back to this step.

---

## Step 3: Install Node.js

Node.js is the tool that handles the part of DeskPebble that draws what you see on screen.

1. Open <https://nodejs.org> in your browser.
2. Download the **LTS** version (LTS means "long-term support"; it is more stable). Choose the **Windows installer**, whose file name ends in `.msi`.
3. Open the downloaded `.msi` file and click through like this:
   1. **Next**
   2. Check **I accept the terms in the License Agreement**, then click **Next**
   3. **Next** (no need to change the install location)
   4. **Next** (no need to change the features to install)
   5. On the **Tools for Native Modules** page, **don't check** the option below; just click **Next**
   6. **Install**. When "Do you want to allow this app to make changes to your device?" pops up, click "**Yes**"
   7. **Finish**

---

## Step 4: Install Git

Git is the tool that downloads the code.

1. Open <https://git-scm.com/download/win> in your browser.
2. Click "**Click here to download**" to get the 64-bit installer.
3. Open the downloaded file. When "Do you want to allow this app to make changes to your device?" pops up, click "**Yes**".
4. The installer has many pages. **Don't change anything**: keep clicking **Next**, and finally click **Install**.
5. When it's done, click **Finish**.

---

## Step 5: Open Command Prompt and check the tools

1. Click "**Start**" in the bottom-left corner.
2. Just type `cmd`.
3. Click "**Command Prompt**".

You'll see a black window with a line of text ending in `>`. That's Command Prompt.

> **Tip**: open Command Prompt only **after** installing the tools from steps 1–4. If you opened it before that, close it and open it again.

**Check that the tools are installed** by running these one line at a time:

```
cargo --version
```

```
node --version
```

```
git --version
```

You should see:

- a line that starts with `cargo 1.`
- a line that starts with `v24` or a bigger number (for example `v24.11.0`)
- a line that starts with `git version 2.`

> **Tip**: if you see `'cargo' is not recognized as an internal or external command, operable program or batch file.`, close Command Prompt and open it again first. If that doesn't help, restart the computer and try again.

---

## Step 6: Download the DeskPebble code

We'll put the code in a folder called `C:\dev`.

> Why not "Documents" or "Desktop"? On many computers those two folders sync to cloud storage automatically. A build creates tens of thousands of small files, and syncing them makes the computer very slow.

1. Create the `C:\dev` folder:

   ```
   mkdir C:\dev
   ```

   (If you see "A subdirectory or file C:\dev already exists.", that's fine. Go on to the next step.)

2. Move to `C:\dev`:

   ```
   cd /d C:\dev
   ```

3. Download the code:

   ```
   git clone https://github.com/grtfou/deskpebble.git
   ```

   When you see something like `Resolving deltas: 100%`, it's downloaded.

4. Go into the folder you just downloaded:

   ```
   cd deskpebble
   ```

The last line should now be `C:\dev\deskpebble>`.

> **Tip**: if you close Command Prompt later, after opening it again first run `cd /d C:\dev\deskpebble` to get back to this folder before continuing with the steps below.

---

## Step 7: Download the packages DeskPebble needs

Packages are small programs other people wrote that we can use directly. Run:

```
npm ci
```

It takes a few seconds to a minute. When you see something like `added 21 packages` at the end, it's done.

> **Tip**: an `npm warn` (warning) is fine; you can ignore it. Only an `npm error` means a problem. See "[If something goes wrong](#if-something-goes-wrong)" at the end.

---

## Step 8: Check that the code works (optional)

DeskPebble comes with "automatic checks" that confirm the code works on your computer. If you don't want to wait, skip straight to step 9.

1. Check the on-screen part:

   ```
   npm test
   ```

   If you see `ℹ fail 0` at the end, nothing failed.

2. Check the main program (the first time takes about 5–10 minutes):

   ```
   cd src-tauri
   ```

   ```
   cargo test
   ```

   Many lines of `Compiling …` appear; this is normal. If you see `test result: ok.` with `0 failed` at the end, it passed.

3. Go back to the `deskpebble` folder:

   ```
   cd ..
   ```

---

## Step 9: Build

> **Don't want to install it?** Skip steps 9 and 10, and go to "[Use DeskPebble without installing](#use-deskpebble-without-installing)".

Time to make DeskPebble! Run:

```
npm run tauri build -- --bundles nsis
```

- The first time takes about **5–15 minutes**, depending on how fast your computer is.
- The first build also downloads the tool that makes the installer, so you need an internet connection.
- Lines of `Compiling …` keep scrolling by. This is normal, so please be patient.

When you see something like this at the end, it's done:

```
    Finished 1 bundle at:
        C:\dev\deskpebble\src-tauri\target\release\bundle\nsis\DeskPebble_0.5.0_x64-setup.exe
```

`DeskPebble_0.5.0_x64-setup.exe` is the DeskPebble installer.

---

## Step 10: Install DeskPebble

1. Run this command to open the folder that holds the installer:

   ```
   start src-tauri\target\release\bundle\nsis
   ```

2. A File Explorer window opens with **DeskPebble_0.5.0_x64-setup.exe** inside.
3. Double-click it. Keep clicking **Next**, then **Install**, and finally **Finish**.
4. Click "**Start**" in the bottom-left corner, find **DeskPebble** and click it to open it.

If a dark calendar appears in the top-left corner of the screen, and the DeskPebble icon appears in the bottom-right corner next to the clock, it worked! 🎉

(The icon may be hidden inside the small "**^**" arrow next to the clock.)

Next, read the [user guide](using.md) to learn how to use DeskPebble.

> **To remove DeskPebble**: open Settings → Apps, find DeskPebble and click "Uninstall".

---

## Use DeskPebble without installing

This way replaces steps 9 and 10: you make only the program file, `deskpebble.exe`, put it in a folder of your own and open it from there. Do steps 1–8 first.

**Make it and open it**

1. If DeskPebble is running, quit it: click the icon → "**結束 DeskPebble**" (Quit DeskPebble).
2. In the `C:\dev\deskpebble` folder, run:

   ```
   npm run tauri build -- --no-bundle
   ```

   The first time takes about **5–15 minutes**. When it's done, there is a line that starts with ``Finished `release` profile``, and no error after it.

3. Make a folder to keep the program in. We'll use `C:\DeskPebble`:

   ```
   mkdir C:\DeskPebble
   ```

4. Copy the program into it:

   ```
   copy /Y src-tauri\target\release\deskpebble.exe C:\DeskPebble\
   ```

   "1 file(s) copied." means it worked.

5. Open the folder:

   ```
   start C:\DeskPebble
   ```

6. Double-click **deskpebble**. When the dark calendar appears, it worked! 🎉
7. To open DeskPebble when the computer starts, click the icon → "**開機時啟動**" (Start at login).

> **Tip**: this way adds nothing to the Start menu. For a quick way to open it, right-click **deskpebble** → "Send to" → "Desktop (create shortcut)".

**Where your data is**

Not next to the program, but in `%APPDATA%\com.deskpebble.desktop\`, the same place the installed DeskPebble uses. DeskPebble makes this folder by itself the first time it opens, also on a new computer. So:

- Replacing `deskpebble.exe` with a newer one does not touch your events and notes.
- **Copying only `deskpebble.exe` to another computer does not bring your events and notes along**: DeskPebble starts empty there. To bring them, also copy the data folder, as described in [Where your data is kept](using.md#11-where-your-data-is-kept).

**Things to watch out for**

- **Don't open the copy inside `src-tauri\target`** for everyday use. The next build has to replace that file, and can't while it is running.
- **After moving or renaming the folder**, "開機時啟動" (Start at login) still looks for the old place, and DeskPebble won't open at startup. Open it from the new place, then click "開機時啟動" twice: once to turn it off, once to turn it on.
- **WebView2 is not installed for you.** DeskPebble needs this Microsoft component to draw its windows. Windows 10 usually has it already, but if nothing appears when you open DeskPebble, get the "Evergreen Bootstrapper" from <https://developer.microsoft.com/microsoft-edge/webview2/>, install it and try again.
- **On another computer**, you only need to copy `deskpebble.exe`; the tools from steps 1–4 are not needed there. It has to be 64-bit Windows 10 as well.
- **Don't go back to an older version.** An older DeskPebble may not be able to read data that a newer one has saved.

**If you installed DeskPebble before**

The two use the same data, so your events and notes are still there. Only one can run at a time, so it is best to keep just one:

1. Quit DeskPebble from its menu.
2. Open Settings → Apps, find DeskPebble and click "Uninstall". **Don't check** the box about deleting the application data: your events and notes would be gone.
3. Open `C:\DeskPebble\deskpebble.exe`. Uninstalling turned off "開機時啟動" (Start at login), so turn it on again if you want it.

**To remove it**

1. Turn off "開機時啟動" (Start at login) first, then quit DeskPebble.
2. Delete the `C:\DeskPebble` folder.
3. Your events and notes stay in `%APPDATA%\com.deskpebble.desktop\`. Delete that folder too only if you don't want them any more.

---

## Updating to a new version later

**If you installed DeskPebble (step 10):**

1. First quit the running DeskPebble: click the icon → "**結束 DeskPebble**" (Quit DeskPebble).
2. In Command Prompt, run these one line at a time:

   ```
   cd /d C:\dev\deskpebble
   ```

   ```
   git pull
   ```

   ```
   npm ci
   ```

   ```
   npm run tauri build -- --bundles nsis
   ```

3. Follow [step 10](#step-10-install-deskpebble) to install the new installer again. Your events and notes won't be lost, because they are kept somewhere else.
4. If the installer says an older version is installed (for example, when going from 0.1.0 to 0.5.0), choose "**Do not uninstall**" and click **Next**. "Uninstall before installing" is chosen at first, but it would turn off "開機時啟動" (Start at login). If you do end up in the uninstaller, **don't check** the box about deleting the application data: your events and notes would be gone.

**If you use it without installing:**

1. First quit the running DeskPebble: click the icon → "**結束 DeskPebble**" (Quit DeskPebble).
2. In Command Prompt, run these one line at a time:

   ```
   cd /d C:\dev\deskpebble
   ```

   ```
   git pull
   ```

   ```
   npm ci
   ```

   ```
   npm run tauri build -- --no-bundle
   ```

   ```
   copy /Y src-tauri\target\release\deskpebble.exe C:\DeskPebble\
   ```

3. Open `C:\DeskPebble\deskpebble.exe` again. Your events and notes are still there. "About" in the icon's menu shows the version and the build date, so you can check that it is the new one.

---

## If something goes wrong

| What you see | Why | What to do |
|---|---|---|
| `'cargo' is not recognized as an internal or external command, operable program or batch file.` | Rust isn't installed properly, or Command Prompt wasn't reopened | Close Command Prompt and open it again. If that doesn't help, restart the computer; if it still doesn't work, redo step 2. |
| `'node'` (or `'npm'`) `is not recognized as an internal or external command…` | Node.js isn't installed properly, or Command Prompt wasn't reopened | Close Command Prompt and open it again. If that doesn't help, redo step 3. |
| `'git' is not recognized as an internal or external command…` | Git isn't installed properly | Redo step 4. |
| `linker 'link.exe' not found` | The C++ build tools aren't installed properly | Redo step 1, and remember to check "Desktop development with C++". |
| A line with `could not find` and `Cargo.toml`, or `Could not read package.json` | You're not in the right folder | Run `cd /d C:\dev\deskpebble` first, then try again. |
| `fatal: destination path 'deskpebble' already exists` | The code was already downloaded | No need to download it again. Run `cd /d C:\dev\deskpebble` and continue with the next step. |
| The download stops halfway, or you see words like `network` or `timed out` | The internet connection is unstable | Check your connection, then run the same command again. |
| `The process cannot access the file because it is being used by another process.` (when copying `deskpebble.exe`) | DeskPebble is still running | Click the icon → "**結束 DeskPebble**" (Quit DeskPebble), then run the `copy` command again. |
| "Windows protected your PC" appears when you install or open DeskPebble | Windows doesn't recognize a program you built yourself | Click "**More info**", then "**Run anyway**". |

If you still can't solve it:

1. In Command Prompt, select **the whole error message** with the mouse and press **Ctrl + C** to copy it.
2. Go to <https://github.com/grtfou/deskpebble/issues>, open a new issue (New issue), paste the error message, and write down which step you were on.
