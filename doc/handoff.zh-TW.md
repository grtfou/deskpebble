# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-20 17:19（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- 第 7 階段（連續事件、循環事件、事件總覽；使用者在 2026-12-20 同意）已寫好，AI 也在測試版的實際程式中檢查過（計畫書附錄 K）。它在 `feature/multi-day-yearly-events-overview` 的 pull request 裡。**使用者還沒試用。**
- macOS 上的測試全部通過（2026-12-20）：Rust 50 項（`cargo test`）、前端 37 項（`npm test`）。
- macOS：使用者已在實際程式中確認全部項目，24 小時常駐也通過（計畫書附錄 G）。
- Windows 10（第 5 階段）：使用者編譯了 `main`，程式碼不用改，計畫書附錄 B 全部正常；用 `measure-mem.ps1` 量的記憶體低於 250 MB（2026-12-18，計畫書附錄 H）。**第一版完成。**
- 使用者從 `/Applications/DeskPebble.app` 執行 DeskPebble：含連結輸入框修正的版本，但沒有新的日曆預設大小（那只影響第一次啟動）。真實資料：日曆 190 × 180，一張便條，沒有事件（2026-12-20）；`events.json` 是第 2 版。

## 本輪已完成

第 7 階段；設計在 docs/implementation-plan.md（「第 7 階段」、3.5、5.2、5.6）。
- `src-tauri/src/model.rs`：事件有 `endDate` 和 `repeat`；`events.json` 是第 3 版（較舊的檔案會升級）；存檔時檢查。
- `src-tauri/src/occurrences.rs`（新）：計算事件顯示在哪些天，以及總覽的順序。`list_events`、浮窗和新的 `list_all_events` 都用它。
- `src-tauri/src/popups.rs`、`tray.rs`：`overview` 視窗，從選單的「事件總覽…」開啟；`open_editor` 可以帶事件代號。
- `src/editor/`：開始日、「連續事件」和結束日、「循環事件（每年）」。`src/overview/`（新）：事件列表，每個事件有垃圾桶。`src/calendar/`、`src/tooltip/`、`src/shared/dates.ts`：每一天的記號、範圍文字。
- `src-tauri/Info.plist`（新）：宣告 App 是繁體中文；沒有它，macOS 的日期選擇器會是英文。
- 審查後的修正：編輯視窗是 320 × 660，螢幕較矮時會縮小（`popups.rs` 的 `editor_height`）並可以捲動；備註框不再蓋住下面的文字（`editor.css`）。
- 文件：計畫書、project.md 和使用教學都已更新。

## 卡關點／已知問題

- `events.json` 變成第 3 版之後（在第 7 階段的版本第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- AI 的工具無法在背景操作原生選單；這類測試要由使用者做。使用者同意全螢幕控制時，可以用加上 `--spike-normal-level` 啟動的測試版檢查日曆的右鍵選單（日曆在桌面層時，點擊會被當成點到 Finder）。用另一個識別碼編譯的測試版可以和使用者的 DeskPebble 同時執行：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`，啟動時加上 `--data-dir=<資料夾>`。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **使用者試用第 7 階段。** 和使用者一起照計畫書附錄 K「還需要你確認」逐項確認；要修正的話多半在 `src/editor/main.ts` 和 `src/overview/main.ts`。之後由使用者合併 pull request。
2. **Windows 上的第 7 階段。** 使用者在 Windows 10 電腦上編譯（docs/windows-build.md），並檢查計畫書附錄 B 的日曆部分；日期欄的版面問題會在 `src/editor/editor.css`。
3. **這些都通過後，** 由使用者決定接下來做什麼（第二版候選：每月和每週的循環事件、到時間提醒、`.ics` 匯入匯出）。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
