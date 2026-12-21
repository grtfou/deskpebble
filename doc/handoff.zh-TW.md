# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-21（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- 第 7 階段（連續事件、循環事件、事件總覽；使用者在 2026-12-20 同意）已寫好，AI 也在測試版的實際程式中檢查過（計畫書附錄 K）。已在 2026-12-20 合併到 `main`（https://github.com/grtfou/deskpebble/pull/4 ）。使用者已在 macOS 上試用，沒有問題。**Windows 上還沒試過。**
- macOS 上的測試全部通過（2026-12-21）：Rust 53 項（`cargo test`）、前端 37 項（`npm test`）。
- 第 8 階段（成功提示框）已寫好，AI 也在測試版檢查過（計畫書附錄 L）；已開 PR，等使用者確認。
- macOS：使用者已在實際程式中確認全部項目，24 小時常駐也通過（計畫書附錄 G）。
- Windows 10（第 5 階段）：使用者編譯了 `main`，程式碼不用改，計畫書附錄 B 全部正常；用 `measure-mem.ps1` 量的記憶體低於 250 MB（2026-12-18，計畫書附錄 H）。**第一版完成。**
- 第 7 階段的版本已安裝在 `/Applications/DeskPebble.app`，從 2026-12-20 17:21 開始執行；舊版在垃圾桶。日曆＋1 張便條，啟動後：50.6 MB，5 個程序。真實資料：日曆 190 × 180，一張便條；`events.json` 現在是第 3 版。

## 本輪已完成

第 8 階段：成功提示框（使用者 2026-12-21 同意；計畫書「第 8 階段」，結果在附錄 L）。依使用者要求，提示框放在編輯視窗或事件總覽的正中央，而不是螢幕中央。已審核（修了一處：保險計時器改成從提示框出現時算），已 commit 到 `feature/success-toast` 並開 PR。
- `src-tauri/src/popups.rs`：浮窗狀態存 hover 浮窗或提示框（`PopupContent`，共用一組顯示編號）；`show_toast` 置中到呼叫視窗（編輯視窗或事件總覽；依使用者要求從螢幕中央改成視窗中央）；`toast_done` 在頁面淡出後隱藏，另有出現 3 秒後的保險；`hide_hover`（日曆、編輯視窗）不動提示框，`hide_popup`（「隱藏全部」）兩種都隱藏。
- `src-tauri/src/commands.rs`：`save_event`、`delete_event` 改成 `async`，存好後顯示「已新增事件」／「已儲存變更」／「已刪除事件」；新指令 `toast_done`。`main.rs`、`window_manager.rs`：接線。
- `src/tooltip/`（提示框、SVG 打勾、1.5 秒 CSS 淡出；頁面事件 `popup-show`）、`src/shared/api.ts`。
- 文件：計畫書（第 8 階段、附錄 B 新項目、附錄 L）、project.md、使用教學。

## 卡關點／已知問題

- **Windows：安裝後第一次開啟會卡住（2026-12-21 回報，原因未明）。** 每次裝新版後第一次開啟，一點日期就卡住（編輯器沒出現，工作列顯示 DeskPebble「沒有回應」）；關掉再開就一切正常。不是同步指令的死結：`open_editor` 已經是 `async`。線索：編輯器是啟動後第一個新建的 WebView2 視窗；安裝程式會強制結束舊版，舊版的 WebView2 程序（同一個資料夾）可能在新版啟動時還在結束中；桌面視窗的擁有者是檔案總管的桌面視窗，兩個程式的輸入佇列因此連在一起；Windows 上的 `set_focus` 會呼叫 `SetForegroundWindow`（還會模擬按一下 Alt）。使用者是勾安裝程式最後一頁的「執行 DeskPebble」開啟的；自己從開始選單開會不會卡還不知道。Tauri 的 NSIS 安裝程式做了什麼（2026-12-21 讀了 `installer.nsi`、`includes/process.nsh` 和 nsis-tauri-utils 的 `nsis-process/src/lib.rs`）：安裝前用 Restart Manager 關掉執行中的舊版（`RmShutdown` 加 `RmForceShutdown`），所以舊版是被強制結束，不是正常結束；最後一頁的勾選會呼叫 `RunAsUser`，安裝程式沒有提升權限時，它就是由（32 位元的）安裝程式直接 `ShellExecuteW`，不等待。程式還沒改，計畫等使用者做兩個測試（見 Next Steps）。
- `events.json` 變成第 3 版之後（在第 7 階段的版本第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- AI 的工具無法在背景操作原生選單；這類測試要由使用者做。使用者同意全螢幕控制時，可以用加上 `--spike-normal-level` 啟動的測試版檢查日曆的右鍵選單（日曆在桌面層時，點擊會被當成點到 Finder）。用另一個識別碼編譯的測試版可以和使用者的 DeskPebble 同時執行：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`，啟動時加上 `--data-dir=<資料夾>`。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **第 8 階段：使用者確認提示框。** 在 `feature/success-toast` 分支，已開往 `main` 的 PR（還沒合併）。使用者在實機確認 AI 做不到的部分（計畫書附錄 L「待你確認」）：外觀、從事件總覽刪除、提示框顯示時 hover；接著在 Windows 上確認（附錄 B）。外觀的修改在 `src/tooltip/tooltip.css`；位置在 `src-tauri/src/popups.rs` 的 `centered`。使用者滿意後再合併。
2. **Windows 安裝後卡住（見已知問題）。** 使用者在 Windows 上做兩個測試：（A）先從工作列選單結束 DeskPebble，再安裝，最後一頁勾「執行」；（B）安裝時最後一頁不勾，等一分鐘，再從開始選單開。A 卡、B 不卡 → 原因在安裝程式的啟動方式；A 不卡 → 原因在強制結束舊版（WebView2 資料夾或殘留的 WebView2 程序）。另外要 `deskpebble.log` 最後幾行。再經使用者同意，在 `src-tauri/src/popups.rs`（`open_editor`）建立視窗的每一步加上計時紀錄，做成 Windows 版測試。
3. **Windows 上的第 7 階段。** 使用者在 Windows 10 電腦上拉取 `main` 並編譯（docs/windows-build.md），再檢查計畫書附錄 B 的日曆部分；日期欄的版面問題會在 `src/editor/editor.css`。
4. **下一個功能。** 由使用者選擇（第二版候選：每月和每週的循環事件、到時間提醒、`.ics` 匯入匯出）；先討論並寫進 docs/implementation-plan.md，再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
