# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。過去的紀錄（每個階段做了什麼、檢查和確認的結果）在 docs/implementation-plan.md 的第 7 節和附錄 C～O。

**最後更新：** 2026-12-27 11:50（UTC+8）

## 目前狀況

- **GitHub：** `main` 已有第 0～9 階段、「About」、0.5.0 版和第三次程式碼審查（分支 `fix/third-review`）。
- **macOS：** 第 0～9 階段使用者都確認過。`/Applications/DeskPebble.app` 用的是使用者的真實資料（一張便條；`events.json` 是第 3 版）。它在 2026-12-27 已自行確認兩國 2027 年的假日。
- **Windows 10：** 第 0～6 階段確認過（2026-12-18）。還沒在上面編譯或試過的：第 7～9 階段、「About」、安裝後卡住的修正、不安裝直接使用，以及第二次和第三次程式碼審查。
- **測試：** macOS 上 Rust 83 個（另有 2 個手動執行）、前端 46 個全過。

## 本輪已完成

**第三次全面程式碼審查（2026-12-27）：修正五個問題，並整理文件。** 細節、檢查和還要確認的項目：計畫書附錄 O。
- `src-tauri/src/window_manager.rs`、`popups.rs`（Windows）：讓視窗不出現在工作列和 Alt+Tab 的樣式，每次顯示、鎖定、解鎖後都重設一次；之前會被視窗函式庫改掉。
- `popups.rs`：hover 浮窗和提示框出現在日期或視窗所在的螢幕，在 Dock 或工作列下面時也一樣（`pick_screen`）。
- `desktop/mod.rs`：`move_window` 用目的地螢幕的縮放比例放置視窗（影響 macOS 上幾個螢幕比例不同的情況）。
- `holidays/mod.rs`：自動更新先等 60 秒，啟動時還沒有網路，就不會用掉當天唯一的機會。`source.rs`：日本的檔案裡，日期多出一段時會拒絕。
- `src/overview/`：事件刪不掉時，底部用紅字說明原因。
- 文件：更新計畫書的狀態、指令、資料檔和選單；其中的專案結構複本改成指向 doc/project.md；修正月曆示意圖的星期；精簡這份文件。

## 卡關點／已知問題

- **Windows：在程式執行中安裝新版後，第一次點日期會卡住**（2026-12-21 回報）。原因還不確定；修正已在 `main`，還沒在 Windows 上試過。使用者的測試、最可能的猜測和修正：計畫書第 7 節「修正：Windows 安裝後卡住」。
- 不要用舊版開啟真實資料：第 7 階段之前的版本不接受第 3 版的 `events.json`。
- 還沒回答的問題（2026-12-26 問過使用者）：假日自動更新到 12 月底都沒成功時，也要跳出對話框嗎？現在這種失敗只寫進紀錄檔。AI 建議要。如果要：先寫進計畫書，再改 `src-tauri/src/holidays/mod.rs` 的 `day_started` 和 `update`。

**測試程式**
- 同時只能執行一個 DeskPebble，除非測試版有自己的識別碼：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`。啟動時加上 `--data-dir=<資料夾>`。在 computer-use 工具用這個識別碼要求權限，AI 就能在背景拍它的視窗，也能點擊。
- 原生選單由使用者檢查。使用者同意全螢幕控制時，用 `--spike-normal-level` 啟動的測試版可以檢查日曆的右鍵選單。
- 想看假日更新失敗的樣子：`open -n --env https_proxy=http://127.0.0.1:9 <程式> --args --data-dir=<資料夾>`，再選「立即更新」。
- Stop hook 只看得到還沒 commit 的變更。

## Next Steps

1. **把第三次審查的修正安裝**到 `/Applications`（使用者在 2026-12-27 要求）：用 `main` 編譯，結束執行中的那一份，再換上新版。要請使用者確認的項目在 docs/implementation-plan.md 附錄 O。
2. **Windows，不安裝直接使用**（使用者之後會自己做）。打開 docs/guide/build-windows.md 的「Use DeskPebble without installing」（不安裝，直接使用），步驟和使用者看到的不同時就改正。使用者用這個版本檢查計畫書附錄 B，以及附錄 M 的 Windows 項目（不會最大化）。要看的地方：選單、對話框、工作列在 `src-tauri/src/desktop/win.rs`；日期欄在 `src/editor/editor.css`；提示框在 `src/tooltip/tooltip.css`。
3. **Windows，卡住的修正**（只有用安裝檔時才需要）。從選單結束舊版後安裝（從 0.1.0 更新時選「Do not uninstall」，不要解除安裝）；接著在新版執行中再安裝三次，每次都勾最後一頁的「執行」並點日期。安裝檔編譯失敗：看 `src-tauri/windows/hooks.nsh`。還是會卡：`deskpebble.log` 裡的「not done after 5 s」會寫出停在 `src-tauri/src/popups.rs` 的哪一步。
4. **下一個功能。** 由使用者選擇（第二版候選：每月和每週的循環事件、到時間提醒、`.ics` 匯入匯出）；先寫進 docs/implementation-plan.md，再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup）、Node 24、只有 Command Line Tools（沒有 Xcode）。一個 1920 × 1080、100% 的螢幕。
- nvm 的 `npm` 和 `npx` 連結是壞的：改用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`。`npm run tauri build` 會直接呼叫 `npm`，所以要先在 `PATH` 前面放一個執行那個檔案的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘，之後 1.5～2 分鐘。
- 檢查 Windows 程式的型別（約 3 分鐘；不是編譯出程式），在 `src-tauri` 執行：`RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<repo 外的資料夾> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`，並在 `PATH` 放一個代用的 `llvm-rc`，它只要建立 `/fo` 後面指定的檔案。
