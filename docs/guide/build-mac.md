# Build DeskPebble on a Mac

English | [繁體中文](build-mac.zh-TW.md)

This guide takes you step by step through making DeskPebble on a Mac.

"Building" means turning the code (text written for people to read) into a program the computer can run directly. Follow along, and at the end you'll have a **DeskPebble.app** that you can put in the Applications folder and use.

## Contents

- [Before you start](#before-you-start)
- [Step 1: Open Terminal](#step-1-open-terminal)
- [Step 2: Install the Command Line Tools](#step-2-install-the-command-line-tools)
- [Step 3: Install Rust](#step-3-install-rust)
- [Step 4: Install Node.js](#step-4-install-nodejs)
- [Step 5: Download the DeskPebble code](#step-5-download-the-deskpebble-code)
- [Step 6: Download the packages DeskPebble needs](#step-6-download-the-packages-deskpebble-needs)
- [Step 7: Check that the code works (optional)](#step-7-check-that-the-code-works-optional)
- [Step 8: Build](#step-8-build)
- [Step 9: Move it into the Applications folder](#step-9-move-it-into-the-applications-folder)
- [Updating to a new version later](#updating-to-a-new-version-later)
- [If something goes wrong](#if-something-goes-wrong)

---

## Before you start

**You need:**

- A Mac with macOS 10.15 or later.
  - This guide was tried on a Mac with an Intel chip (macOS 15).
  - On Macs with Apple chips (M1 or later) the steps are the same, but they haven't been tried yet.
- An internet connection.
- About **8 GB** of free disk space.
- This Mac's login password (installers will ask for it).
- About **30 minutes to 1 hour**. Most of that time is waiting for downloads and the build.

**A few words first:**

| Word | Meaning |
|---|---|
| Terminal | A program that comes with the Mac. You type in it to tell the computer what to do. |
| Command | A line you type in Terminal, for example `node --version`. |
| Run a command | Paste the command into Terminal, then press **Enter** (return). |
| Folder | A folder in Finder. |

**How to "run a command":**

1. In this guide, select the command in a gray box with the mouse and press **⌘ Command + C** to copy it.
   (When reading this guide on GitHub, you can also click the copy button in the top-right corner of the gray box.)
2. Click the Terminal window and press **⌘ Command + V** to paste.
3. Press **Enter** (return).
4. Wait until it finishes. Finished means a new line you can type on appears at the bottom, ending with `%`.

> **Tip**: paste only one command at a time. Wait until one finishes before pasting the next.

---

## Step 1: Open Terminal

1. Press **⌘ Command + Space**. A search box appears in the middle of the screen.
2. Type `Terminal`.
3. Press **Enter**.

You'll see a white or black window with a line of text ending in `%`. That's Terminal.

**Don't close this window yet.** The next steps all use it.

---

## Step 2: Install the Command Line Tools

The Command Line Tools are a free toolkit from Apple. They include the tools needed to build programs, and `git`, which downloads code.

1. In Terminal, run:

   ```bash
   xcode-select --install
   ```

2. A small window pops up. Click "**Install**", then "**Agree**".
3. Wait for it to download and install. This takes about 10–30 minutes.
4. When you see "**The software was installed**", click "**Done**".

> **Tip**: if Terminal shows `command line tools are already installed`, your Mac already has them. Go straight to the next step.

**Check that it worked** by running:

```bash
git --version
```

If you see a line that starts with `git version 2.`, it's installed.

---

## Step 3: Install Rust

Rust is the programming language of DeskPebble's main program.

1. In Terminal, run (this line is long, so copy the whole line):

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Some text appears, ending with:

   ```
   1) Proceed with standard installation (default - just press enter)
   2) Customize installation
   3) Cancel installation
   >
   ```

   Just press **Enter**, which means "install the standard way".
3. Wait for it to download and install. When you see `Rust is installed now. Great!`, it's done.
4. **Close Terminal completely, then open it again** (go back to step 1). This way Terminal can find the Rust you just installed.

**Check that it worked** by running:

```bash
cargo --version
```

If you see a line that starts with `cargo 1.`, it's installed.

> **Tip**: if you installed Rust some other way before (`cargo --version` already shows a version), you don't need to install it again.

---

## Step 4: Install Node.js

Node.js is the tool that handles the part of DeskPebble that draws what you see on screen.

1. Open <https://nodejs.org> in your browser.
2. Download the **LTS** version (LTS means "long-term support"; it is more stable). Choose the **macOS installer**, whose file name ends in `.pkg`.
3. Open the downloaded `.pkg` file, click "**Continue**" each time, agree to the license, then click "**Install**".
4. Type this Mac's login password.
5. When you see "The installation was successful", click "**Close**".
6. **Close Terminal completely, then open it again.**

**Check that it worked** by running:

```bash
node --version
```

If you see a version that starts with `v24` or a bigger number (for example `v24.11.0`), it's installed.

> **Tip**: if the number is smaller than 24 (for example `v20`), DeskPebble's checks won't work. Download the newest LTS version from nodejs.org and install it again.

---

## Step 5: Download the DeskPebble code

We'll put the code in your home folder (the folder in the Finder sidebar with a little house icon, named after your account).

1. First move to your home folder:

   ```bash
   cd ~
   ```

2. Download the code:

   ```bash
   git clone https://github.com/grtfou/deskpebble.git
   ```

   When you see something like `Resolving deltas: 100%`, it's downloaded.

3. Go into the folder you just downloaded:

   ```bash
   cd deskpebble
   ```

Your home folder now has a new folder called `deskpebble`.

> **Tip**: if you close Terminal later, after opening it again first run `cd ~/deskpebble` to get back to this folder before continuing with the steps below.

---

## Step 6: Download the packages DeskPebble needs

Packages are small programs other people wrote that we can use directly. Run:

```bash
npm ci
```

It takes a few seconds to a minute. When you see something like `added 21 packages` at the end, it's done.

> **Tip**: a yellow `npm warn` (warning) is fine; you can ignore it. Only a red `npm error` means a problem. See "[If something goes wrong](#if-something-goes-wrong)" at the end.

---

## Step 7: Check that the code works (optional)

DeskPebble comes with "automatic checks" that confirm the code works on your computer. If you don't want to wait, skip straight to step 8.

1. Check the on-screen part:

   ```bash
   npm test
   ```

   If you see `ℹ fail 0` at the end, nothing failed.

2. Check the main program (the first time takes about 3–5 minutes):

   ```bash
   cd src-tauri
   ```

   ```bash
   cargo test
   ```

   Many lines of `Compiling …` appear; this is normal. If you see `test result: ok.` with `0 failed` at the end, it passed.

3. Go back to the `deskpebble` folder:

   ```bash
   cd ..
   ```

---

## Step 8: Build

Time to make DeskPebble! Run:

```bash
npm run tauri build -- --bundles app
```

- The first time takes about **3–10 minutes**, depending on how fast your computer is.
- Lines of `Compiling …` keep scrolling by. This is normal, so please be patient.

When you see something like this at the end, it's done:

```
    Finished 1 bundle at:
        /Users/your-account/deskpebble/src-tauri/target/release/bundle/macos/DeskPebble.app
```

---

## Step 9: Move it into the Applications folder

1. Run this command to open the folder that holds DeskPebble.app:

   ```bash
   open src-tauri/target/release/bundle/macos
   ```

2. A Finder window opens with **DeskPebble** inside.
3. Find "**Applications**" in the Finder sidebar.
4. Drag **DeskPebble** onto "**Applications**" and let go.
5. Open the Applications folder and double-click **DeskPebble**.

If a dark calendar appears in the top-left corner of the screen, and the DeskPebble icon appears on the right of the menu bar at the very top, it worked! 🎉

Next, read the [user guide](using.md) to learn how to use DeskPebble.

> **Tip**: if Applications already has an older DeskPebble, quit the old one first (click the menu bar icon → "結束 DeskPebble" (Quit DeskPebble)), then drag the new one in and click "**Replace**". Your events and notes won't be lost, because they are kept somewhere else.

---

## Updating to a new version later

In Terminal, run these one line at a time:

```bash
cd ~/deskpebble
```

```bash
git pull
```

```bash
npm ci
```

```bash
npm run tauri build -- --bundles app
```

Then follow [step 9](#step-9-move-it-into-the-applications-folder) to put the new DeskPebble into the Applications folder, replacing the old one.

---

## If something goes wrong

| What you see | Why | What to do |
|---|---|---|
| `command not found: cargo` | Rust isn't installed properly, or Terminal wasn't reopened | Close Terminal completely and open it again. If that doesn't help, do step 3 again. |
| `command not found: npm` or `command not found: node` | Node.js isn't installed properly, or Terminal wasn't reopened | Close Terminal completely and open it again. If that doesn't help, do step 4 again. |
| `xcrun: error: invalid active developer path` | The Command Line Tools aren't installed properly | Do step 2 again. |
| A line with `could not find` and `Cargo.toml`, or `Could not read package.json` | You're not in the right folder | Run `cd ~/deskpebble` first, then try again. |
| `fatal: destination path 'deskpebble' already exists` | The code was already downloaded | No need to download it again. Run `cd ~/deskpebble` and continue with the next step. |
| The download stops halfway, or you see words like `network` or `timed out` | The internet connection is unstable | Check your connection, then run the same command again. |
| When opening DeskPebble, macOS says it "can't be opened" or "cannot be checked for malicious software" | macOS doesn't recognize a program you built yourself | Open System Settings → Privacy & Security, scroll down and click "**Open Anyway**". |

If you still can't solve it:

1. Select **the whole red error message** in Terminal and press ⌘ Command + C to copy it.
2. Go to <https://github.com/grtfou/deskpebble/issues>, open a new issue (New issue), paste the error message, and write down which step you were on.
