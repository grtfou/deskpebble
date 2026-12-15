# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-15 18:37（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～5 階段都已實作，也在 GitHub 上。第 6 階段（新便條放在日曆旁邊、事件類別、日曆的右鍵選單）已完成，使用者已在測試版確認，已 commit 到 `main` 並 push 到 GitHub，也包含程式碼審核後的修正。
- macOS 上的測試全部通過（2026-12-15）：Rust 35 項（`cargo test`）、前端 34 項（`npm test`）。含第 6 階段全部內容的 release 版 `DeskPebble.app` 已建好，在 `src-tauri/target/release/bundle/macos/`。
- 使用者已在實際程式中確認：第 0～2 階段。macOS 資源（計畫書附錄 G）：92.2 MB、CPU 0.01%、1.79 秒內顯示 6 個視窗。
- 使用者每天從 `/Applications/DeskPebble.app`（仍是第 5 階段的版本）執行 DeskPebble，用的是真正的資料。第 6 階段的版本還沒裝進去。

## 本輪已完成

第 6 階段，已和使用者討論計畫並取得同意（決定寫在計畫書的決策紀錄，結果寫在附錄 J）：
- `src-tauri/src/window_manager.rs`：`create_note` 把新便條放在日曆旁邊（`note_by_calendar` 讀取日曆視窗和它所在的螢幕；`beside_calendar` 是純粹的規則：右邊，放不下改左邊、下面、上面，只用整張便條都放得進日曆所在螢幕的那一邊；位置已有便條時往下、往遠離日曆的方向錯開 30 px，最多 7 次，再換下一邊）。原本「主螢幕中央」的放法只留給沒有日曆視窗的時候。
- `src-tauri/src/model.rs`：`EVENT_CATEGORIES`（11 個代號，固定順序＝編輯視窗的順序＝月曆上的優先順序）；`Event.category` 和 `EventInput.category`（選填，存檔時檢查）；`events.json` 第 2 版，附第 1 版的升級（補上 `"category": null`）。`store.rs` 有透過真的檔案測試升級。`commands.rs`：`save_event` 存入類別。
- `src/shared/categories.ts`（新檔）：名稱、顏色和自己畫的 SVG 徽章（彩色圓底、白色圖案）；`dayCategories`、`findCategory`、`badge`。`tests/categories.test.ts` 也檢查它的代號和 Rust 的清單一致。
- 月曆：日期數字不變；第一個類別的徽章在格子右上角，還有其他類別時下方加「+」；只有沒有類別的日期才顯示圓點（方案 B，使用者選的）。浮窗：每個事件前面有徽章。事件編輯視窗：類別按鈕（「無」加 11 個，兩排各六個）和當天列表的徽章；編輯視窗改成 320 × 500。
- 使用者已檢查測試版：便條位置、類別和日曆選單都正常（計畫書附錄 J）。日曆上 WebView 內建的「Reload」維持拿掉（使用者的決定：在那裡沒有用處）。
- 日曆的右鍵選單（使用者要放進系統匣選單的全部項目）：`src-tauri/src/tray.rs` 改用 `build_menu` 建立系統匣選單；系統匣建立一次，`show_calendar_menu` 則在每次按右鍵時重新建一份（勾選記號是目前的狀態，項目代號相同，兩邊都由 `on_menu_event` 處理）。`commands.rs` 新增 `show_calendar_menu` 指令（在 `main.rs` 註冊）；`src/calendar/main.ts` 擋掉 WebView 內建的選單（只有「Reload」），改呼叫這個指令。
- 文件（都有中文版）：doc/project.md、docs/implementation-plan.md（1.1、決策紀錄、3.5、5.1～5.5、第 6 階段、附錄 J）、docs/guide/using.md。
- 第 6 階段 commit 的程式碼審核：兩個小問題，都已在後續的 commit 修正。在日曆上按右鍵時，現在也會清掉目前停留的日期，選單關掉後浮窗才能再出現（`src/calendar/main.ts`）。手動改過檔案而出現的不認識類別代號，在編輯視窗儲存那個事件時會被清掉（存檔本來就拒絕不認識的代號）；`model.rs` 和計畫書 3.5 已改成這樣寫。
- 和第 6 階段一起 commit 的：上一輪 CLAUDE.md 的修改（收尾第 4 項，只改給 AI 的文件時，等下一次功能 commit 一起送出）。

## 卡關點／已知問題

- 使用者把第 6 階段的版本裝起來、用真正的資料改過一次事件後，`events.json` 就變成第 2 版。之後舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- 第 5 階段（Windows）：`src-tauri/src/desktop/win.rs` 從來沒有編譯過。這台 Mac 的 Rust 沒有 Windows 目標；每個 API 的函式簽章都已對照套件原始碼確認。只有使用者的 Windows 10 電腦能編譯。
- 第 3～4 階段（macOS）還沒確認。AI 的工具無法操作原生選單和選單列圖示，要由使用者測試（Next Steps 第 3 項）。
- 改寫歷史之後，其他地方的 clone（使用者的 Windows 電腦）已經和 GitHub 對不上：請重新 clone，或執行 `git fetch origin` 再執行 `git reset --hard origin/main`（會丟掉本機的修改）。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **安裝第 6 階段。** 要每天使用新版時，使用者先結束自己的 DeskPebble，再用 `src-tauri/target/release/bundle/macos/DeskPebble.app` 取代 `/Applications/DeskPebble.app`（見 docs/guide/build-mac.md）；第一次改動事件時，`events.json` 會變成第 2 版（見「卡關點／已知問題」）。
2. **Windows 編譯（第 5 階段）。** 先讓 Windows 電腦上的 clone 對上改寫後的歷史（見「卡關點／已知問題」）。然後問使用者在 Windows 10 上編譯的結果。步驟在 docs/windows-build.md；編譯錯誤會指到 `src-tauri/src/desktop/win.rs`。接著和使用者一起跑完計畫書附錄 B，並把 `scripts/measure-mem.ps1` 的數字記到計畫書附錄 H。
3. **macOS 測試（第 3～4 階段，計畫書附錄 A）。** 請使用者測試：便條右鍵選單（粗體、設定連結、移除連結、紙張顏色；在 `src-tauri/src/commands.rs` 的 `show_note_menu` 建立）；點連結會開瀏覽器；系統匣選單（便條背景不透明度、隱藏全部／顯示全部、開機時啟動；`src-tauri/src/tray.rs`）；24 小時常駐（`scripts/measure-mem.sh deskpebble 60`，記憶體不應該持續成長）。修正沒通過的項目；結果記到計畫書附錄 G。
4. **這些都通過後，** 由使用者決定接下來做什麼（第二版候選：重複事件、到時間提醒、`.ics` 匯入匯出）。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
