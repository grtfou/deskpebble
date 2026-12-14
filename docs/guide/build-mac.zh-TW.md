# 在 Mac 上編譯 DeskPebble

[English](build-mac.md) | 繁體中文

這份教學會一步一步帶你在 Mac 上做出 DeskPebble。

「編譯」就是把程式碼（寫給人看的文字）變成電腦可以直接執行的程式。照著做，最後你會得到一個 **DeskPebble.app**，可以放進「應用程式」資料夾裡使用。

## 目錄

- [開始之前](#開始之前)
- [第 1 步：打開「終端機」](#第-1-步打開終端機)
- [第 2 步：安裝 Command Line Tools](#第-2-步安裝-command-line-tools)
- [第 3 步：安裝 Rust](#第-3-步安裝-rust)
- [第 4 步：安裝 Node.js](#第-4-步安裝-nodejs)
- [第 5 步：下載 DeskPebble 的程式碼](#第-5-步下載-deskpebble-的程式碼)
- [第 6 步：下載 DeskPebble 需要的套件](#第-6-步下載-deskpebble-需要的套件)
- [第 7 步：檢查程式有沒有問題（可以跳過）](#第-7-步檢查程式有沒有問題可以跳過)
- [第 8 步：編譯](#第-8-步編譯)
- [第 9 步：放進「應用程式」資料夾](#第-9-步放進應用程式資料夾)
- [以後要更新到新版本](#以後要更新到新版本)
- [遇到問題怎麼辦](#遇到問題怎麼辦)

---

## 開始之前

**你需要準備：**

- 一台 Mac，系統是 macOS 10.15 或更新的版本。
  - 這份教學在 Intel 晶片的 Mac（macOS 15）上試過。
  - Apple 晶片（M1 以後）的 Mac，步驟也一樣，但還沒有實際試過。
- 可以上網。
- 大約 **8 GB** 的硬碟空間。
- 這台 Mac 的登入密碼（安裝軟體時會問）。
- 大約 **30 分鐘到 1 小時**。大部分的時間是在等下載和編譯。

**先認識幾個詞：**

| 詞 | 意思 |
|---|---|
| 終端機 | Mac 內建的程式。在裡面打字，就能叫電腦做事。 |
| 指令 | 在終端機裡打的一行字，例如 `node --version`。 |
| 執行指令 | 把指令貼進終端機，再按 **Enter**（return）。 |
| 資料夾 | 就是 Finder 裡的資料夾。 |

**怎麼「執行指令」：**

1. 在這份教學裡，用滑鼠選取灰色框框裡的指令，按 **⌘ Command + C** 複製。
   （在 GitHub 上看這份教學時，也可以按灰色框框右上角的複製按鈕。）
2. 點一下終端機的視窗，按 **⌘ Command + V** 貼上。
3. 按 **Enter**（return）。
4. 等它跑完。跑完的意思是：最下面又出現一行可以打字的地方，最後面有一個 `%`。

> **小提醒**：一次只貼一行指令。等上一行跑完，再貼下一行。

---

## 第 1 步：打開「終端機」

1. 按 **⌘ Command + 空白鍵**，畫面中間會出現搜尋框。
2. 打「**終端機**」（或英文 `Terminal`）。
3. 按 **Enter**。

你會看到一個白色或黑色的視窗，裡面有一行字，最後面是 `%`。這就是終端機。

**這個視窗先不要關**，後面的步驟都會用到它。

---

## 第 2 步：安裝 Command Line Tools

Command Line Tools 是 Apple 提供的免費工具包，裡面有編譯程式需要的工具，也有下載程式碼用的 `git`。

1. 在終端機執行：

   ```bash
   xcode-select --install
   ```

2. 會跳出一個小視窗，按「**安裝**」，再按「**同意**」。
3. 等它下載和安裝，大約要 10～30 分鐘。
4. 看到「**已安裝軟體**」，按「**完成**」。

> **小提醒**：如果終端機出現 `command line tools are already installed`，表示你的 Mac 已經裝好了，直接跳到下一步。

**檢查有沒有裝好**，執行：

```bash
git --version
```

看到 `git version 2.` 開頭的一行字，就是裝好了。

---

## 第 3 步：安裝 Rust

Rust 是 DeskPebble 主程式用的程式語言。

1. 在終端機執行（這一行很長，請整行複製）：

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. 畫面會出現一段英文，最後面是：

   ```
   1) Proceed with standard installation (default - just press enter)
   2) Customize installation
   3) Cancel installation
   >
   ```

   直接按 **Enter**，表示「用標準的方式安裝」。
3. 等它下載和安裝。看到 `Rust is installed now. Great!` 就完成了。
4. **把終端機整個關掉，再重新打開一次**（回到第 1 步）。這樣終端機才會找得到剛剛裝好的 Rust。

**檢查有沒有裝好**，執行：

```bash
cargo --version
```

看到 `cargo 1.` 開頭的一行字，就是裝好了。

> **小提醒**：如果你以前已經用其他方法裝過 Rust（執行 `cargo --version` 已經看得到版本），就不用再裝一次。

---

## 第 4 步：安裝 Node.js

Node.js 是用來處理 DeskPebble 畫面那一部分程式的工具。

1. 用瀏覽器打開 <https://nodejs.org>。
2. 下載 **LTS** 版本（LTS 的意思是「長期支援」，比較穩定）。請選 **macOS 安裝程式**，檔名的最後面是 `.pkg`。
3. 打開下載好的 `.pkg` 檔，一直按「**繼續**」，同意授權條款，再按「**安裝**」。
4. 輸入這台 Mac 的登入密碼。
5. 看到「安裝成功」，按「**關閉**」。
6. **把終端機整個關掉，再重新打開一次。**

**檢查有沒有裝好**，執行：

```bash
node --version
```

看到 `v24` 或更大的數字開頭（例如 `v24.11.0`），就是裝好了。

> **小提醒**：數字比 24 小（例如 `v20`），DeskPebble 的檢查程式會不能用。請到 nodejs.org 下載新的 LTS 版本，再裝一次。

---

## 第 5 步：下載 DeskPebble 的程式碼

我們把程式碼放在你的「個人專屬」資料夾裡（就是 Finder 側邊欄裡、有小房子圖示、名字是你的帳號名稱的那個資料夾）。

1. 先移到個人專屬資料夾：

   ```bash
   cd ~
   ```

2. 下載程式碼：

   ```bash
   git clone https://github.com/grtfou/deskpebble.git
   ```

   看到 `Resolving deltas: 100%` 之類的字，就是下載好了。

3. 進到剛下載的資料夾：

   ```bash
   cd deskpebble
   ```

現在你的個人專屬資料夾裡，多了一個叫 `deskpebble` 的資料夾。

> **小提醒**：之後如果關掉了終端機，重新打開後要先執行 `cd ~/deskpebble`，回到這個資料夾，才能繼續下面的步驟。

---

## 第 6 步：下載 DeskPebble 需要的套件

套件是別人寫好、可以直接拿來用的小程式。執行：

```bash
npm ci
```

大約幾秒到 1 分鐘。最後看到 `added 21 packages` 之類的字，就是完成了。

> **小提醒**：出現黃色的 `npm warn`（警告）沒關係，可以不用管它。出現紅色的 `npm error`（錯誤）才是有問題，請看最後面的「[遇到問題怎麼辦](#遇到問題怎麼辦)」。

---

## 第 7 步：檢查程式有沒有問題（可以跳過）

DeskPebble 有寫好的「自動檢查」，可以確認程式在你的電腦上運作正常。不想等的話，可以直接跳到第 8 步。

1. 檢查畫面的部分：

   ```bash
   npm test
   ```

   最後面看到 `ℹ fail 0`，表示沒有任何一項失敗。

2. 檢查主程式的部分（第一次大約要 3～5 分鐘）：

   ```bash
   cd src-tauri
   ```

   ```bash
   cargo test
   ```

   會出現很多行 `Compiling …`，這是正常的。最後面看到 `test result: ok.`，而且 `0 failed`，就是通過了。

3. 回到 `deskpebble` 資料夾：

   ```bash
   cd ..
   ```

---

## 第 8 步：編譯

終於要做出 DeskPebble 了！執行：

```bash
npm run tauri build -- --bundles app
```

- 第一次大約要 **3～10 分鐘**，要看電腦的速度。
- 畫面會一直跑出 `Compiling …`，這是正常的，請耐心等。

最後看到類似這樣的字，就完成了：

```
    Finished 1 bundle at:
        /Users/你的帳號/deskpebble/src-tauri/target/release/bundle/macos/DeskPebble.app
```

---

## 第 9 步：放進「應用程式」資料夾

1. 執行這個指令，打開放著 DeskPebble.app 的資料夾：

   ```bash
   open src-tauri/target/release/bundle/macos
   ```

2. 會跳出一個 Finder 視窗，裡面有 **DeskPebble**。
3. 在 Finder 的側邊欄找到「**應用程式**」。
4. 把 **DeskPebble** 拖到「**應用程式**」上面，放開。
5. 打開「應用程式」資料夾，連按兩下 **DeskPebble**。

螢幕左上角出現深色的月曆，螢幕最上面的選單列右邊出現 DeskPebble 的小圖示，就成功了！🎉

接下來，請看[使用說明](using.zh-TW.md)，學怎麼用 DeskPebble。

> **小提醒**：如果「應用程式」裡已經有舊的 DeskPebble，請先把舊的關掉（點選單列的小圖示 →「結束 DeskPebble」），再拖進去，按「**取代**」。你的事件和便條不會不見，因為它們存在另一個地方。

---

## 以後要更新到新版本

在終端機一行一行執行：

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

然後照[第 9 步](#第-9-步放進應用程式資料夾)，把新的 DeskPebble 放進「應用程式」資料夾，取代舊的。

---

## 遇到問題怎麼辦

| 你看到的字 | 原因 | 怎麼做 |
|---|---|---|
| `command not found: cargo` | Rust 沒裝好，或終端機沒有重新打開 | 把終端機整個關掉再打開。還是不行的話，再做一次第 3 步。 |
| `command not found: npm` 或 `command not found: node` | Node.js 沒裝好，或終端機沒有重新打開 | 把終端機整個關掉再打開。還是不行的話，再做一次第 4 步。 |
| `xcrun: error: invalid active developer path` | Command Line Tools 沒裝好 | 再做一次第 2 步。 |
| 有 `could not find` 和 `Cargo.toml` 的一行字，或 `Could not read package.json` | 不在正確的資料夾裡 | 先執行 `cd ~/deskpebble`，再試一次。 |
| `fatal: destination path 'deskpebble' already exists` | 程式碼已經下載過了 | 不用再下載。執行 `cd ~/deskpebble`，然後繼續下一步。 |
| 下載到一半停住、或出現 `network`、`timed out` 之類的字 | 網路不穩 | 確認網路正常，再執行一次同一行指令。 |
| 打開 DeskPebble 時，說「無法打開」或「無法檢查是否有惡意軟體」 | macOS 不認得這個自己做的程式 | 打開「系統設定」→「隱私權與安全性」，往下捲，按「**仍要打開**」。 |

還是解決不了的話：

1. 把終端機裡**整段紅色的錯誤訊息**選取起來，按 ⌘ Command + C 複製。
2. 到 <https://github.com/grtfou/deskpebble/issues> 開一個新的問題回報（New issue），把錯誤訊息貼上去，並寫下你做到第幾步。
