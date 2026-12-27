# 在 Windows 10 上編譯 DeskPebble

[English](build-windows.md) | 繁體中文

這份教學會一步一步帶你在 Windows 10 上做出 DeskPebble。

「編譯」就是把程式碼（寫給人看的文字）變成電腦可以直接執行的程式。照著做，最後你會得到一個 DeskPebble 的**安裝檔**，連按兩下就能把 DeskPebble 裝到電腦上。不想安裝的話，也可以只做出程式檔，直接打開來用：請看「[不安裝，直接使用 DeskPebble](#不安裝直接使用-deskpebble)」。

> **注意**：DeskPebble 的第一版在 Windows 10 上可以使用，但最新的功能還沒在上面試過。編譯或使用時遇到問題，請照最後面的「[遇到問題怎麼辦](#遇到問題怎麼辦)」回報。想幫忙做完整測試的話，請看 [Windows 測試清單](../windows-build.zh-TW.md)。

## 目錄

- [開始之前](#開始之前)
- [第 1 步：安裝 C++ 編譯工具](#第-1-步安裝-c-編譯工具)
- [第 2 步：安裝 Rust](#第-2-步安裝-rust)
- [第 3 步：安裝 Node.js](#第-3-步安裝-nodejs)
- [第 4 步：安裝 Git](#第-4-步安裝-git)
- [第 5 步：打開「命令提示字元」，檢查工具](#第-5-步打開命令提示字元檢查工具)
- [第 6 步：下載 DeskPebble 的程式碼](#第-6-步下載-deskpebble-的程式碼)
- [第 7 步：下載 DeskPebble 需要的套件](#第-7-步下載-deskpebble-需要的套件)
- [第 8 步：檢查程式有沒有問題（可以跳過）](#第-8-步檢查程式有沒有問題可以跳過)
- [第 9 步：編譯](#第-9-步編譯)
- [第 10 步：安裝 DeskPebble](#第-10-步安裝-deskpebble)
- [不安裝，直接使用 DeskPebble](#不安裝直接使用-deskpebble)
- [以後要更新到新版本](#以後要更新到新版本)
- [遇到問題怎麼辦](#遇到問題怎麼辦)

---

## 開始之前

**你需要準備：**

- 一台 Windows 10（64 位元）的電腦，版本是 1803 或更新。
  - 查版本的方法：按 **Win + R**（Win 是有視窗圖案的那個鍵），輸入 `winver`，按 Enter。跳出來的視窗裡會寫「版本 22H2」之類的字。
- 可以上網。
- 大約 **15 GB** 的硬碟空間（C++ 編譯工具很大）。
- 可以安裝軟體的權限。安裝時，如果跳出「你要允許此 App 變更你的裝置嗎？」，要能按「**是**」。
- 大約 **1～2 小時**。大部分的時間是在等下載和安裝。

> **公司的電腦**：安裝軟體前，請先確認公司允許你安裝這些工具。

**先認識幾個詞：**

| 詞 | 意思 |
|---|---|
| 命令提示字元 | Windows 內建的程式。在裡面打字，就能叫電腦做事。 |
| 指令 | 在命令提示字元裡打的一行字，例如 `node --version`。 |
| 執行指令 | 把指令貼進命令提示字元，再按 **Enter**。 |
| 資料夾 | 就是檔案總管裡的資料夾。 |

**怎麼「執行指令」：**

1. 在這份教學裡，用滑鼠選取灰色框框裡的指令，按 **Ctrl + C** 複製。
   （在 GitHub 上看這份教學時，也可以按灰色框框右上角的複製按鈕。）
2. 點一下命令提示字元的視窗，按 **Ctrl + V** 貼上（或在視窗裡按一下滑鼠右鍵，也會貼上）。
3. 按 **Enter**。
4. 等它跑完。跑完的意思是：最下面又出現一行像 `C:\dev\deskpebble>` 這樣、最後面是 `>` 的字。

> **小提醒**：一次只貼一行指令。等上一行跑完，再貼下一行。

---

## 第 1 步：安裝 C++ 編譯工具

Rust 在 Windows 上需要微軟免費提供的 C++ 編譯工具（Visual Studio Build Tools）才能做出程式。這是最大、最久的一步。

1. 用瀏覽器打開 <https://visualstudio.microsoft.com/visual-cpp-build-tools/>。
2. 按「**下載 Build Tools**」（Download Build Tools）。
3. 打開下載好的檔案（檔名像是 `vs_BuildTools.exe`）。跳出「你要允許此 App 變更你的裝置嗎？」時，按「**是**」。
4. 按「**繼續**」，等它準備一下，會出現「Visual Studio Installer」視窗。
5. 在「**工作負載**」這一頁，勾選「**使用 C++ 的桌面開發**」（英文是 Desktop development with C++）。
6. 右邊的「安裝詳細資料」**不用改**，保留原本勾好的項目就好。
7. 按右下角的「**安裝**」。
8. 等它下載和安裝，大約要 20～60 分鐘。
9. 裝好以後，如果它請你重新啟動電腦，就重新啟動。

---

## 第 2 步：安裝 Rust

Rust 是 DeskPebble 主程式用的程式語言。

1. 用瀏覽器打開 <https://rustup.rs>。
2. 按「**rustup-init.exe (64-bit)**」下載。
3. 打開下載好的 `rustup-init.exe`，會出現一個黑色的視窗。
4. 畫面上有一段英文，請找到這幾行：

   ```
   default host triple: x86_64-pc-windows-msvc
   ...
   1) Proceed with standard installation (default - just press enter)
   2) Customize installation
   3) Cancel installation
   >
   ```

   確認 `default host triple` 那一行的最後面是 **msvc**，然後直接按 **Enter**，表示「用標準的方式安裝」。
5. 等它下載和安裝。看到 `Rust is installed now. Great!`，再按一次 **Enter**，視窗就會關掉。

> **小提醒**：如果畫面一開始出現 `Rust Visual C++ prerequisites`，表示第 1 步沒有裝好。請按視窗右上角的 **X** 把它關掉，回去重做第 1 步，再回來做這一步。

---

## 第 3 步：安裝 Node.js

Node.js 是用來處理 DeskPebble 畫面那一部分程式的工具。

1. 用瀏覽器打開 <https://nodejs.org>。
2. 下載 **LTS** 版本（LTS 的意思是「長期支援」，比較穩定）。請選 **Windows 安裝程式**，檔名的最後面是 `.msi`。
3. 打開下載好的 `.msi` 檔。安裝程式是英文的，照下面這樣按：
   1. **Next**（下一步）
   2. 勾選 **I accept the terms in the License Agreement**（我同意授權條款），按 **Next**
   3. **Next**（安裝位置不用改）
   4. **Next**（要安裝的項目不用改）
   5. 看到 **Tools for Native Modules** 這一頁時，**不要勾選**下面的選項，直接按 **Next**
   6. **Install**（安裝）。跳出「你要允許此 App 變更你的裝置嗎？」時，按「**是**」
   7. **Finish**（完成）

---

## 第 4 步：安裝 Git

Git 是用來下載程式碼的工具。

1. 用瀏覽器打開 <https://git-scm.com/download/win>。
2. 按「**Click here to download**」，下載 64 位元的安裝檔。
3. 打開下載好的檔案。跳出「你要允許此 App 變更你的裝置嗎？」時，按「**是**」。
4. 安裝程式是英文的，而且有很多頁。**全部都不用改**，一直按 **Next**，最後按 **Install**。
5. 裝好以後，按 **Finish**。

---

## 第 5 步：打開「命令提示字元」，檢查工具

1. 按左下角的「**開始**」。
2. 直接打 `cmd`。
3. 點選「**命令提示字元**」。

你會看到一個黑色的視窗，裡面有一行字，最後面是 `>`。這就是命令提示字元。

> **小提醒**：一定要在裝好第 1～4 步的工具**之後**，才打開命令提示字元。如果在那之前就打開了，請把它關掉，再重新打開一次。

**檢查工具有沒有裝好**，一行一行執行：

```
cargo --version
```

```
node --version
```

```
git --version
```

應該會看到：

- `cargo 1.` 開頭的一行字
- `v24` 或更大的數字開頭（例如 `v24.11.0`）的一行字
- `git version 2.` 開頭的一行字

> **小提醒**：如果看到 `'cargo' 不是內部或外部命令、可執行的程式或批次檔。`，請先把命令提示字元關掉再打開；還是不行的話，重新啟動電腦再試一次。

---

## 第 6 步：下載 DeskPebble 的程式碼

我們把程式碼放在 `C:\dev` 這個資料夾裡。

> 為什麼不放在「文件」或「桌面」？因為這兩個資料夾在很多電腦上會自動同步到雲端硬碟。編譯時會產生上萬個小檔案，同步它們會讓電腦變得很慢。

1. 建立 `C:\dev` 資料夾：

   ```
   mkdir C:\dev
   ```

   （如果出現「子目錄或檔案 C:\dev 已經存在。」，沒關係，繼續下一步。）

2. 移到 `C:\dev`：

   ```
   cd /d C:\dev
   ```

3. 下載程式碼：

   ```
   git clone https://github.com/grtfou/deskpebble.git
   ```

   看到 `Resolving deltas: 100%` 之類的字，就是下載好了。

4. 進到剛下載的資料夾：

   ```
   cd deskpebble
   ```

現在最後面那一行應該是 `C:\dev\deskpebble>`。

> **小提醒**：之後如果關掉了命令提示字元，重新打開後要先執行 `cd /d C:\dev\deskpebble`，回到這個資料夾，才能繼續下面的步驟。

---

## 第 7 步：下載 DeskPebble 需要的套件

套件是別人寫好、可以直接拿來用的小程式。執行：

```
npm ci
```

大約幾秒到 1 分鐘。最後看到 `added 21 packages` 之類的字，就是完成了。

> **小提醒**：出現 `npm warn`（警告）沒關係，可以不用管它。出現 `npm error`（錯誤）才是有問題，請看最後面的「[遇到問題怎麼辦](#遇到問題怎麼辦)」。

---

## 第 8 步：檢查程式有沒有問題（可以跳過）

DeskPebble 有寫好的「自動檢查」，可以確認程式在你的電腦上運作正常。不想等的話，可以直接跳到第 9 步。

1. 檢查畫面的部分：

   ```
   npm test
   ```

   最後面看到 `ℹ fail 0`，表示沒有任何一項失敗。

2. 檢查主程式的部分（第一次大約要 5～10 分鐘）：

   ```
   cd src-tauri
   ```

   ```
   cargo test
   ```

   會出現很多行 `Compiling …`，這是正常的。最後面看到 `test result: ok.`，而且 `0 failed`，就是通過了。

3. 回到 `deskpebble` 資料夾：

   ```
   cd ..
   ```

---

## 第 9 步：編譯

> **不想安裝嗎？** 跳過第 9、10 步，直接看「[不安裝，直接使用 DeskPebble](#不安裝直接使用-deskpebble)」。

終於要做出 DeskPebble 了！執行：

```
npm run tauri build -- --bundles nsis
```

- 第一次大約要 **5～15 分鐘**，要看電腦的速度。
- 第一次編譯時，它還會自動下載做安裝檔用的工具，所以要能上網。
- 畫面會一直跑出 `Compiling …`，這是正常的，請耐心等。

最後看到類似這樣的字，就完成了：

```
    Finished 1 bundle at:
        C:\dev\deskpebble\src-tauri\target\release\bundle\nsis\DeskPebble_0.5.0_x64-setup.exe
```

`DeskPebble_0.5.0_x64-setup.exe` 就是 DeskPebble 的安裝檔。

---

## 第 10 步：安裝 DeskPebble

1. 執行這個指令，打開放著安裝檔的資料夾：

   ```
   start src-tauri\target\release\bundle\nsis
   ```

2. 會跳出一個檔案總管視窗，裡面有 **DeskPebble_0.5.0_x64-setup.exe**。
3. 連按兩下它。安裝程式是英文的：一直按 **Next**（下一步），再按 **Install**（安裝），最後按 **Finish**（完成）。
4. 按左下角的「**開始**」，找到 **DeskPebble**，點一下打開它。

螢幕左上角出現深色的月曆，螢幕右下角、時鐘旁邊出現 DeskPebble 的小圖示，就成功了！🎉

（小圖示可能藏在時鐘旁邊的「**^**」小箭頭裡面。）

接下來，請看[使用說明](using.zh-TW.md)，學怎麼用 DeskPebble。

> **想移除 DeskPebble 的話**：打開「設定」→「應用程式」，找到 DeskPebble，按「解除安裝」。

---

## 不安裝，直接使用 DeskPebble

這個做法取代第 9、10 步：只做出程式檔 `deskpebble.exe`，放進你自己的資料夾，從那裡打開。請先做完第 1～8 步。

**做出來並打開**

1. 如果 DeskPebble 正在開著，先關掉它：點小圖示 →「**結束 DeskPebble**」。
2. 在 `C:\dev\deskpebble` 資料夾裡執行：

   ```
   npm run tauri build -- --no-bundle
   ```

   第一次大約要 **5～15 分鐘**。完成時會出現 ``Finished `release` profile`` 開頭的一行字，而且後面沒有錯誤。

3. 建立一個放程式的資料夾。這裡用 `C:\DeskPebble`：

   ```
   mkdir C:\DeskPebble
   ```

4. 把程式複製進去：

   ```
   copy /Y src-tauri\target\release\deskpebble.exe C:\DeskPebble\
   ```

   看到「複製了 1 個檔案。」就是成功了。

5. 打開這個資料夾：

   ```
   start C:\DeskPebble
   ```

6. 連按兩下 **deskpebble**。出現深色的月曆，就成功了！🎉
7. 想在開機時自動打開的話，點小圖示 →「**開機時啟動**」。

> **小提醒**：這個做法不會在「開始」裡加上 DeskPebble。想要方便打開的話，在 **deskpebble** 上按滑鼠右鍵 →「傳送到」→「桌面（建立捷徑）」。

**你的資料在哪裡**

資料不在程式旁邊，而是在 `%APPDATA%\com.deskpebble.desktop\`，和安裝版的 DeskPebble 是同一個地方。第一次打開時，DeskPebble 會自己建立這個資料夾，在新電腦上也一樣。所以：

- 用新版的 `deskpebble.exe` 換掉舊的，不會動到你的事件和便條。
- **只把 `deskpebble.exe` 複製到另一台電腦，事件和便條不會跟著過去**：那裡的 DeskPebble 一開始是空的。想一起帶過去，要把資料夾也複製過去，做法請看[你的資料放在哪裡](using.zh-TW.md#11-你的資料放在哪裡)。

**要注意的事**

- **平常不要直接打開 `src-tauri\target` 裡面的那一份。** 下次編譯時要換掉那個檔案，它開著的話就換不掉。
- **搬動資料夾或改名字之後**，「開機時啟動」還是會去找舊的位置，開機時就不會打開 DeskPebble。請從新的位置打開它，再點兩次「開機時啟動」：第一次關掉，第二次重新打開。
- **不會自動幫你裝 WebView2。** DeskPebble 要靠這個微軟的元件才能顯示視窗。Windows 10 通常已經有了；如果打開 DeskPebble 後什麼都沒出現，請到 <https://developer.microsoft.com/microsoft-edge/webview2/> 下載「Evergreen Bootstrapper」（常青啟動載入器），裝好再試一次。
- **要在另一台電腦上用**，只要複製 `deskpebble.exe` 就好，那台電腦不用裝第 1～4 步的工具。那台電腦也要是 64 位元的 Windows 10。
- **不要換回舊版。** 新版存過的資料，舊版的 DeskPebble 可能讀不懂。

**如果以前安裝過 DeskPebble**

兩種做法用的是同一份資料，所以你的事件和便條都還在。一次只能開一個，所以最好只留一個：

1. 從選單結束 DeskPebble。
2. 打開「設定」→「應用程式」，找到 DeskPebble，按「解除安裝」。**不要勾選**刪除程式資料的那個框，不然你的事件和便條會不見。
3. 打開 `C:\DeskPebble\deskpebble.exe`。解除安裝會關掉「開機時啟動」，需要的話請重新打開。

**想移除的話**

1. 先關掉「開機時啟動」，再結束 DeskPebble。
2. 刪除 `C:\DeskPebble` 資料夾。
3. 事件和便條還會留在 `%APPDATA%\com.deskpebble.desktop\`。確定不要了，才把那個資料夾也刪掉。

---

## 以後要更新到新版本

**有安裝 DeskPebble 的話（第 10 步）：**

1. 先把正在開著的 DeskPebble 關掉：點小圖示 →「**結束 DeskPebble**」。
2. 在命令提示字元一行一行執行：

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

3. 照[第 10 步](#第-10-步安裝-deskpebble)，再安裝一次新的安裝檔。你的事件和便條不會不見，因為它們存在另一個地方。
4. 如果安裝程式說電腦裡有較舊的版本（an older version，例如從 0.1.0 更新到 0.5.0 時），請選「**Do not uninstall**」（不要解除安裝），再按 **Next**。畫面一開始選的是「Uninstall before installing」（先解除安裝），那樣會關掉「開機時啟動」。萬一進了解除安裝的畫面，**不要勾選**刪除程式資料的那個框，不然你的事件和便條會不見。

**沒有安裝、直接使用的話：**

1. 先把正在開著的 DeskPebble 關掉：點小圖示 →「**結束 DeskPebble**」。
2. 在命令提示字元一行一行執行：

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

3. 重新打開 `C:\DeskPebble\deskpebble.exe`。你的事件和便條都還在。小圖示選單裡的「About」會顯示版本和編譯日期，可以用來確認是不是新版。

---

## 遇到問題怎麼辦

| 你看到的字 | 原因 | 怎麼做 |
|---|---|---|
| `'cargo' 不是內部或外部命令、可執行的程式或批次檔。` | Rust 沒裝好，或命令提示字元沒有重新打開 | 把命令提示字元關掉再打開。還是不行的話，重新啟動電腦；再不行，重做第 2 步。 |
| `'node'`（或 `'npm'`）`不是內部或外部命令…` | Node.js 沒裝好，或命令提示字元沒有重新打開 | 把命令提示字元關掉再打開。還是不行的話，重做第 3 步。 |
| `'git' 不是內部或外部命令…` | Git 沒裝好 | 重做第 4 步。 |
| `linker 'link.exe' not found` | C++ 編譯工具沒裝好 | 重做第 1 步，記得勾選「使用 C++ 的桌面開發」。 |
| 有 `could not find` 和 `Cargo.toml` 的一行字，或 `Could not read package.json` | 不在正確的資料夾裡 | 先執行 `cd /d C:\dev\deskpebble`，再試一次。 |
| `fatal: destination path 'deskpebble' already exists` | 程式碼已經下載過了 | 不用再下載。執行 `cd /d C:\dev\deskpebble`，然後繼續下一步。 |
| 下載到一半停住、或出現 `network`、`timed out` 之類的字 | 網路不穩 | 確認網路正常，再執行一次同一行指令。 |
| 複製 `deskpebble.exe` 時，出現檔案「正由另一個程序使用」之類的字 | DeskPebble 還開著 | 點小圖示 →「**結束 DeskPebble**」，再執行一次 `copy` 那行指令。 |
| 安裝或打開 DeskPebble 時出現「Windows 已保護您的電腦」 | Windows 不認得這個自己做的程式 | 按「**其他資訊**」，再按「**仍要執行**」。 |

還是解決不了的話：

1. 在命令提示字元裡，用滑鼠選取**整段錯誤訊息**，按 **Ctrl + C** 複製。
2. 到 <https://github.com/grtfou/deskpebble/issues> 開一個新的問題回報（New issue），把錯誤訊息貼上去，並寫下你做到第幾步。
