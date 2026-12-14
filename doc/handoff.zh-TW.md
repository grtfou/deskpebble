# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-15 05:58（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的所有階段（0～5）都已實作；`main` 已推上 GitHub。
- macOS 上的測試全部通過（2026-12-15 確認）：Rust 26 項（`cargo test`）、前端 29 項（`npm test`）。
- 使用者已在實際程式中確認：第 0～2 階段。macOS 資源（計畫書附錄 G）：92.2 MB、CPU 0.01%、1.79 秒內顯示 6 個視窗。
- 使用者每天從 `/Applications/DeskPebble.app` 執行 DeskPebble，用的是真正的資料。

## 本輪已完成

- `CLAUDE.md`（＋ `CLAUDE.zh-TW.md`）：AI 的三步驟工作流程。開始：讀 doc/project.md 和 doc/handoff.md（兩份都用 `@` 匯入自動載入），第一個回覆開頭寫「已讀取交接進度，目前將從 … 繼續」，檔案不存在就建立。工作中：遵守 project.md。收尾：每完成一項工作就更新這份檔案，不用等使用者要求。
- `doc/project.md`（＋中文版）：目標、第一版範圍、規則、架構、指令。
- `doc/handoff.md`（＋中文版）：這份檔案，包含 CLAUDE.md 要求的段落。
- `.claude/settings.json` ＋ `.claude/hooks/check-docs.sh`：Stop hook。它從 `git status` 找出在 doc/handoff.md 之後被修改的檔案，以及比 `.zh-TW.md` 中文版還新的英文 `.md` 檔。只要有，就擋下 AI 一次並列出清單。每次提醒都記在 `.git/claude-docs-check.stamp`，同樣的變更不會提醒兩次。已在測試用的 repo 測過 8 種情況，包含 handoff 不存在、路徑有空白。
- `docs/implementation-plan.md`（附錄 C，第 593 行）：把一款商業滑鼠的型號和一個商業輸入法的名字，改成「1000 Hz 滑鼠」和「第三方輸入法」。現在 `git grep` 在整個 repo 裡找不到產品名稱。
- 以上內容都已 commit 到 `docs/ai-handoff` 分支並推上 GitHub，在合併到 `main` 的 pull request [#1](https://github.com/grtfou/deskpebble/pull/1) 裡。還沒合併。

## 卡關點／已知問題

- 第 5 階段（Windows）：`src-tauri/src/desktop/win.rs` 從來沒有編譯過。這台 Mac 的 Rust 沒有 Windows 目標；每個 API 的函式簽章都已對照套件原始碼確認。只有使用者的 Windows 10 電腦能編譯。
- 第 3～4 階段（macOS）還沒確認。AI 的工具無法操作原生選單和選單列圖示，要由使用者測試（Next Steps 第 3 項）。
- Stop hook 只看得到還沒 commit 的變更：同一回合內已經 commit 的工作不會被檢查。而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。
- 2026-12-15 以前寫的文件只有中文版：README.md、docs/guide/、docs/implementation-plan.md、docs/windows-build.md。

## Next Steps

1. **合併 pull request #1。** 執行 `gh pr view 1`。如果還沒合併，問使用者要不要合併（合併由使用者決定）。合併後切回 `main` 並 pull。
2. **Windows 編譯（第 5 階段）。** 問使用者在 Windows 10 上編譯的結果。步驟在 docs/windows-build.md；編譯錯誤會指到 `src-tauri/src/desktop/win.rs`。接著和使用者一起跑完計畫書附錄 B，並把 `scripts/measure-mem.ps1` 的數字記到計畫書附錄 H。
3. **macOS 測試（第 3～4 階段，計畫書附錄 A）。** 請使用者測試：便條右鍵選單（粗體、設定連結、移除連結、紙張顏色；在 `src-tauri/src/commands.rs` 的 `show_note_menu` 建立）；點連結會開瀏覽器；系統匣選單（便條背景不透明度、隱藏全部／顯示全部、開機時啟動；`src-tauri/src/tray.rs`）；24 小時常駐（`scripts/measure-mem.sh deskpebble 60`，記憶體不應該持續成長）。修正沒通過的項目；結果記到計畫書附錄 G。
4. **兩邊都通過後，** 由使用者決定接下來做什麼（第二版候選：重複事件、到時間提醒、`.ics` 匯入匯出）。

## 待使用者決定的問題

- 要幫 2026-12-15 以前寫的文件補上英文版嗎？
- 3f78973 以前的 commit（從 0d68081 起），docs/implementation-plan.md 裡還有一個商業產品的名字；3f78973 已經拿掉。要改寫 git 歷史，還是保留？
## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5 分鐘。
