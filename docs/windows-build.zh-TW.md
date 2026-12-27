# DeskPebble：在 Windows 10 上編譯與測試

[English](windows-build.md) | 繁體中文

Windows 專屬的程式碼（`src-tauri/src/desktop/win.rs`）在 Mac 上只能做型別檢查，不能編譯成程式或測試。請照下面的步驟在 Win10 工作機上編譯和測試。如果出現編譯錯誤，把完整的錯誤訊息貼給我就好。

第一次在 Windows 上編譯的話，[入門教學](guide/build-windows.zh-TW.md)有每一步的詳細說明和常見錯誤；這份文件是給開發者的精簡版，加上完整的測試清單。

## 1. 安裝編譯環境（只需要做一次）

1. **Visual Studio Build Tools**（2022 或更新的版本，https://visualstudio.microsoft.com/visual-cpp-build-tools/）
   - 安裝時勾選「使用 C++ 的桌面開發」（Desktop development with C++）。
   - 右側清單保留預設的 MSVC 和 Windows SDK。
2. **Rust**（https://rustup.rs）：下載 `rustup-init.exe`，全部用預設選項（MSVC 工具鏈）。
3. **Node.js 24 LTS**（https://nodejs.org）：前端測試直接執行 TypeScript，需要 24 以上。
4. **Git for Windows**（如果還沒有裝）。
5. **WebView2 Runtime**：Win10 通常已經有（「設定 → 應用程式」裡名稱有 WebView2 的項目）。沒有也沒關係，安裝檔會自動下載。

裝完後開一個新的命令提示字元，確認版本：

```
rustc --version
node --version
```

## 2. 取得程式碼

`main` 分支包含全部內容，clone 下來就可以直接編譯，不用切換分支：

```
git clone https://github.com/grtfou/deskpebble.git
cd deskpebble
```

以後要更新到最新版本，在 `deskpebble` 資料夾裡執行 `git pull`。

## 3. 編譯

在專案資料夾裡依序執行：

```
npm ci
npm test
cd src-tauri
cargo test
cd ..
npm run tauri build -- --bundles nsis
```

- 第一次編譯會花幾分鐘。
- 安裝檔：`src-tauri\target\release\bundle\nsis\DeskPebble_0.5.0_x64-setup.exe`。
- 可以在 DeskPebble 執行中直接安裝：安裝程式會先結束它。只有執行中的是 2026-12-22 以前的版本時，請自己先從選單選「結束 DeskPebble」，否則新版第一次點日期時可能會卡住。
- 蓋過版本號碼較舊的版本（例如 0.1.0）時，安裝程式會先出現一頁，預先選好「Uninstall before installing」（先解除安裝）。請改選「Do not uninstall」（不要解除安裝）：解除安裝會關掉「開機時啟動」，而且那裡刪除程式資料的勾選框會刪掉事件和便條。

### 不安裝，直接使用

只要程式、不要安裝檔的話，把最後一行指令換成：

```
npm run tauri build -- --no-bundle
```

- 結果：`src-tauri\target\release\deskpebble.exe`。只有這一個檔案，旁邊不需要其他檔案。請複製到自己的資料夾（例如 `C:\DeskPebble`）再執行：執行中的檔案，下次編譯時換不掉。
- 它和安裝版是同一個程式，用同一份資料（第 5 節），第一次啟動時會自動建立。兩個一次只能執行一個。
- 更新：從選單結束 DeskPebble、編譯、用新檔案蓋掉舊檔案。
- 安裝程式會做的事要自己處理：電腦裡要已經有 WebView2；開始選單裡沒有 DeskPebble；沒有解除安裝程式（刪除檔案前，先關掉「開機時啟動」）。
- 「開機時啟動」記的是程式的完整路徑：搬動之後，請把這個選項關掉再打開。
- 詳細步驟，以及怎麼從安裝版換過來：[新手教學](guide/build-windows.zh-TW.md#不安裝直接使用-deskpebble)。

## 4. 測試

- 照計畫書**附錄 B** 逐項測試。
- 先用測試資料夾，不影響正式資料：

  ```
  src-tauri\target\release\deskpebble.exe --data-dir=C:\Temp\deskpebble-test
  ```

- **記憶體**：開日曆和 5 張便條，閒置 1 分鐘後執行：

  ```
  powershell -ExecutionPolicy Bypass -File scripts\measure-mem.ps1 -Seconds 60
  ```

  - 便條和日曆沒在使用時，會請 WebView2 降低記憶體用量。想比較差異，可以加上 `--spike-normal-memory` 重開，再量一次。
- **除錯用參數**：
  - `--spike-normal-level`：不套用桌面層設定（工具視窗樣式、桌面擁有者），用來判斷問題是不是桌面層造成的。
  - `--spike-no-desktop-owner`：保留工具視窗樣式，但不把擁有者設成桌面視窗；Win+D 只靠「桌面變成前景時顯示回來」的備案處理。
  - `--spike-debug`：在視窗上顯示滑鼠事件。

## 5. 檔案位置

| 內容 | 位置 |
|---|---|
| 資料檔（事件、便條、設定、抓來的假日） | `%APPDATA%\com.deskpebble.desktop\` |
| 錯誤紀錄（網頁和程式本身的錯誤） | `%LOCALAPPDATA%\com.deskpebble.desktop\logs\deskpebble.log` |
| 開機啟動 | 登錄檔 `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` 裡的 DeskPebble |

## 6. 回報

請把這些結果傳給我（文字或截圖都可以）：

1. 編譯是否成功；失敗的話，附上完整錯誤訊息。
2. 附錄 B 每一項的結果，特別是：
   - 按 Win+D 和工作列最右邊的「顯示桌面」之後，日曆和便條還在不在；
   - 工作列和 Alt+Tab 裡有沒有出現 DeskPebble 的視窗；
   - 縮放比例 100%／125%／150% 時，位置和大小是否正確；
   - 重新啟動「Windows 檔案總管」（工作管理員 → Windows 檔案總管 → 重新啟動）後，日曆和便條是否還在（如果消失了，約 2 秒內會自己回來）；接著再按一次 Win+D，視窗是否還在；
   - 如果 Win+D 有問題，或檔案總管卡住時 DeskPebble 也跟著卡住，改用 `--spike-no-desktop-owner` 再試一次，比較兩種做法。
3. `measure-mem.ps1` 的輸出（有加和沒加 `--spike-normal-memory` 各一次）。
4. 錯誤紀錄檔的內容（如果有的話）。
