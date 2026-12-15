# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-16 05:51（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- macOS 上的測試全部通過（2026-12-16）：Rust 36 項（`cargo test`）、前端 34 項（`npm test`）。
- macOS 上除了 24 小時常駐（計畫書附錄 G），使用者都已在實際程式中確認。第 3～4 階段的便條測試、開機時啟動和結束，全部通過。
- 使用者從 `/Applications/DeskPebble.app` 執行 DeskPebble：含連結輸入框修正的版本，但沒有新的日曆預設大小（那只影響第一次啟動）。真實資料：日曆 190 × 180，沒有便條，也沒有事件；`events.json` 是第 2 版。

## 本輪已完成

- `src/note/main.ts`：連結輸入框用滑鼠點「確定」沒有作用（按 Enter 可以）：WebKit 不會讓被點的按鈕取得焦點，所以網址欄的 `focusout` 在點擊之前就把框關掉了。現在框上的 `mousedown` 處理會讓點網址欄以外地方時，焦點留在網址欄。使用者已在實際程式中確認「確定」和「取消」。
- `src-tauri/src/model.rs`：日曆的預設大小（`Geometry::default`）改成 190 × 180，也就是使用者在用的大小（原本 260 × 250）；新增測試 `default_calendar_size_is_the_chosen_one_and_not_below_the_minimum`。決策紀錄、計畫書 3.5（設定檔範例）和 5.1 已更新。
- 和使用者一起做的便條測試（計畫書附錄 G「便條測試」）：全部通過，也包括「刪除便條…」和開機時啟動。
- 新的 24 小時常駐從 2026-12-16 05:46 開始（DeskPebble 在登入時啟動）：05:49 量到 52.7 MB、CPU 0.00%（附錄 G「24 小時常駐」）。2026-12-15 18:42 開始的那次，因使用者重開 DeskPebble 而中斷。

## 卡關點／已知問題

- `events.json` 變成第 2 版之後（第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- 第 5 階段（Windows）：`src-tauri/src/desktop/win.rs` 從來沒有編譯過。這台 Mac 的 Rust 沒有 Windows 目標；每個 API 的函式簽章都已對照套件原始碼確認。只有使用者的 Windows 10 電腦能編譯。
- AI 的工具無法操作原生選單和選單列圖示；這類測試要由使用者做。
- 改寫歷史之後，其他地方的 clone（使用者的 Windows 電腦）已經和 GitHub 對不上：請重新 clone，或執行 `git fetch origin` 再執行 `git reset --hard origin/main`（會丟掉本機的修改）。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **完成 24 小時常駐（計畫書附錄 G「24 小時常駐」）。** 2026-12-16 05:49 之後，先確認 DeskPebble 中間沒有重開（`ps -o lstart -p $(pgrep -ix deskpebble)` 應該顯示 05:46:25），再跑 `scripts/measure-mem.sh deskpebble 60`，把結果填進中英文兩份的「24 小時後」那一欄：記憶體不應該明顯成長。如果中間重開過，就重新開始量測。
2. **Windows 編譯（第 5 階段）。** 先讓 Windows 電腦上的 clone 對上改寫後的歷史（見「卡關點／已知問題」）。然後問使用者在 Windows 10 上編譯的結果。步驟在 docs/windows-build.md；編譯錯誤會指到 `src-tauri/src/desktop/win.rs`。接著和使用者一起跑完計畫書附錄 B，並把 `scripts/measure-mem.ps1` 的數字記到計畫書附錄 H。
3. **這些都通過後，** 由使用者決定接下來做什麼（第二版候選：重複事件、到時間提醒、`.ics` 匯入匯出）。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
