# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。過去的紀錄（每個階段做了什麼、檢查和確認的結果）在 docs/implementation-plan.md 的第 7 節和附錄 C～P。

**最後更新：** 2026-12-30 13:18（UTC+8）

## 目前狀況

- **GitHub：** `main` 已有第 0～9 階段、「About」、0.5.0 版和第三次程式碼審查（029da07，第 10 號 pull request）。
- **已發 pull request，還沒合併：** 第 10 階段（匯出與匯入、每月循環），分支 `feature/export-import`。AI 已測試；使用者 2026-12-30 在 macOS 用測試版試過，回報沒有問題（能確定的是匯出、取代全部和復原；其他見附錄 P「還沒確認」）。
- **macOS：** 第 0～9 階段使用者都確認過。`/Applications/DeskPebble.app` 是用 `main` 的 029da07 編譯的（2026-12-27 更新），用的是使用者的真實資料（一張便條；`events.json` 是第 3 版）。它在 2026-12-27 已自行確認兩國 2027 年的假日。還要請使用者確認：計畫書附錄 O 和 P 的 macOS 項目。
- **Windows 10：** 第 0～6 階段確認過（2026-12-18）。還沒在上面編譯或試過的：第 7～10 階段、「About」、安裝後卡住的修正、不安裝直接使用，以及第二次和第三次程式碼審查。
- **測試：** macOS 上 Rust 113 個（另有 2 個手動執行）、前端 52 個全過。

## 本輪已完成

**第 10 階段（2026-12-30）：匯出與匯入、每月循環。** 設計：計畫書第 7 節第 10 階段。檢查、使用者試過的和還沒確認的項目：附錄 P。計畫由 AI 事先寫好並審核；依使用者的要求，不放在這個 repo。其中的預設值（計畫書第 2 節標「預設，可改」的）使用者還沒看過。
- `src-tauri/src/transfer/`（新）：`sealed.rs` 加密檔案；`snapshot.rs` 內容、檢查和合併；`mod.rs` 流程、復原和更新視窗。
- `store.rs`（`save_all`、`decode`）、`state.rs`（`change_everything`）：事件、便條和設定一次全部換掉，或完全不變。
- `model.rs`、`occurrences.rs`：`events.json` 第 4 版（`"monthly"`、`notify`）、`notes.json` 第 2 版（`hideFromWidget`）；每月循環，以及總覽的順序。
- `popups.rs`、`tray.rs`、`window_manager.rs`、`commands.rs`：視窗 `transfer` 和它的選單項目；匯入時開啟或關閉便條視窗。
- `src/transfer/`（新）、`src/editor/`（「每月」和「每年」）、`src/overview/`（「每月循環」一區）、`src/note/`（事件 `note-replaced`）、`src/shared/markdown.ts`（清單記號照原樣存檔）。

## 卡關點／已知問題

- **Windows：在程式執行中安裝新版後，第一次點日期會卡住**（2026-12-21 回報）。原因還不確定；修正已在 `main`，還沒在 Windows 上試過。使用者的測試、最可能的猜測和修正：計畫書第 7 節「修正：Windows 安裝後卡住」。
- 這個版本存過檔之後，不要再用舊版開啟真實資料：`main` 的 029da07 不接受第 4 版的 `events.json` 和第 2 版的 `notes.json`（會另存成 `*.broken-<時間>`，改用 `.bak`）。
- 匯入的清單在便條裡顯示成 `- [ ] `；勾選框是 AI 提議的下一步，使用者還沒決定，也還沒開始。
- 還沒回答的問題（2026-12-26 問過使用者）：假日自動更新到 12 月底都沒成功時，也要跳出對話框嗎？現在這種失敗只寫進紀錄檔。AI 建議要。如果要：先寫進計畫書，再改 `src-tauri/src/holidays/mod.rs` 的 `day_started` 和 `update`。

**測試程式**
- 同時只能執行一個 DeskPebble，除非測試版有自己的識別碼：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`。啟動時加上 `--data-dir=<資料夾>`。在 computer-use 工具用這個識別碼要求權限，AI 就能在背景拍它的視窗，也能點擊。
- computer-use 工具不能做 hover，也不能在日曆上拖曳。要看 hover 浮窗：在 repo 外複製一份程式碼，讓日曆頁自己對日期送出 `mouseover`，再編譯。
- 測試版在最前面時，工具不能在密碼欄打字。要測匯入：在 repo 外複製一份程式碼，讓它自己呼叫 `transfer::run_import`；它也可以自己打開視窗 `transfer`（平常只有選單能打開）。
- 便條視窗成為主視窗時（剛開了新便條之後），工具可能拒絕點其他視窗：重開測試版就好。
- 原生選單由使用者檢查。使用者同意全螢幕控制時，用 `--spike-normal-level` 啟動的測試版可以檢查日曆的右鍵選單。
- 想看假日更新失敗的樣子：`open -n --env https_proxy=http://127.0.0.1:9 <程式> --args --data-dir=<資料夾>`，再選「立即更新」。
- Stop hook 只看得到還沒 commit 的變更。

## Next Steps

1. **第 10 階段：完成 pull request。** 先看它的狀態（`gh pr view feature/export-import`）；由使用者合併。之後用 `main` 編譯，經使用者同意再換掉 `/Applications/DeskPebble.app`：從那時起資料檔就是新版本（見卡關點）。使用者還可以試的項目：docs/implementation-plan.md 附錄 P「Still open」（還沒確認）。視窗有問題：看 `src/transfer/main.ts`；匯入有問題：看 `src-tauri/src/transfer/mod.rs`。
2. **Windows，不安裝直接使用**（使用者之後會自己做）。打開 docs/guide/build-windows.md 的「Use DeskPebble without installing」（不安裝，直接使用），步驟和使用者看到的不同時就改正。使用者用這個版本檢查計畫書附錄 B，以及附錄 M 的 Windows 項目（不會最大化）。要看的地方：選單、對話框、工作列在 `src-tauri/src/desktop/win.rs`；日期欄在 `src/editor/editor.css`；提示框在 `src/tooltip/tooltip.css`。
3. **Windows，卡住的修正**（只有用安裝檔時才需要）。從選單結束舊版後安裝（從 0.1.0 更新時選「Do not uninstall」，不要解除安裝）；接著在新版執行中再安裝三次，每次都勾最後一頁的「執行」並點日期。安裝檔編譯失敗：看 `src-tauri/windows/hooks.nsh`。還是會卡：`deskpebble.log` 裡的「not done after 5 s」會寫出停在 `src-tauri/src/popups.rs` 的哪一步。
4. **下一個功能：由使用者選擇。** AI 提議做便條的勾選框（把 `- [ ] ` 和 `- [x] ` 顯示成可以點的方框；從 `src/shared/markdown.ts` 開始）；其他候選：每週的循環事件、到時間提醒、`.ics` 匯入匯出；先寫進 docs/implementation-plan.md，再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup）、Node 24、只有 Command Line Tools（沒有 Xcode）。一個 1920 × 1080、100% 的螢幕。
- nvm 的 `npm` 和 `npx` 連結是壞的：改用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js`。`npm run tauri build` 會直接呼叫 `npm`，所以要先在 `PATH` 前面放一個執行那個檔案的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘，之後 1.5～2 分鐘。
- 檢查 Windows 程式的型別（約 3 分鐘；不是編譯出程式），在 `src-tauri` 執行：`RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<repo 外的資料夾> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`，並在 `PATH` 放一個代用的 `llvm-rc`，它只要建立 `/fo` 後面指定的檔案。
