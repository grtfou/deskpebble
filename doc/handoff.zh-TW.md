# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-15 06:16（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的所有階段（0～5）都已實作；`main` 已推上 GitHub。
- macOS 上的測試全部通過（2026-12-15 確認）：Rust 26 項（`cargo test`）、前端 29 項（`npm test`）。
- 使用者已在實際程式中確認：第 0～2 階段。macOS 資源（計畫書附錄 G）：92.2 MB、CPU 0.01%、1.79 秒內顯示 6 個視窗。
- 使用者每天從 `/Applications/DeskPebble.app` 執行 DeskPebble，用的是真正的資料。
- 有兩個 pull request 等使用者處理：#1（`docs/ai-handoff`：CLAUDE.md、doc/、Stop hook），以及從 `docs/english-versions` 開的那一個（本輪；它也包含 #1 的 commit）。

## 本輪已完成

- **改寫了 git 歷史**（2026-12-15）。之前的 commit 在 `docs/implementation-plan.md` 和 `src/calendar/calendar.css` 裡提到一款商業月曆軟體、一款滑鼠型號和一個輸入法。用 `git filter-branch` 把 `main` 和 `docs/ai-handoff` 每個 commit 裡的這些字改掉；commit 訊息都沒有變。兩個分支都已強制推送（force-push）：`main` 現在是 36fe012。舊歷史的備份在 `.git/backup-before-rewrite.bundle`（只在本機）。
- **舊文件補上英文版。** README.md、docs/guide/using.md、build-mac.md、build-windows.md、docs/windows-build.md、docs/implementation-plan.md 改名成 `name.zh-TW.md`（內容不變），另外寫了新的英文 `name.md`。每一對的標題都一樣，最上面都有切換語言的連結；中文檔連到中文檔，英文檔連到英文檔。英文文件引用 App 的中文介面文字時，會在括號裡附上意思。
- `docs/implementation-plan.md`（＋中文版）：3.3 節加上 `CLAUDE.md` 和 `doc/`，並說明每份文件都有兩種語言版本。
- `doc/project.md`（＋中文版）：拿掉「只有中文」的說明；新增一條規則，說明英文文件怎麼引用中文介面文字；「其他文件」加上 README.md，並註明英文版是 2026-12-15 補上的。

## 卡關點／已知問題

- 第 5 階段（Windows）：`src-tauri/src/desktop/win.rs` 從來沒有編譯過。這台 Mac 的 Rust 沒有 Windows 目標；每個 API 的函式簽章都已對照套件原始碼確認。只有使用者的 Windows 10 電腦能編譯。
- 第 3～4 階段（macOS）還沒確認。AI 的工具無法操作原生選單和選單列圖示，要由使用者測試（Next Steps 第 3 項）。
- 改寫歷史之後，其他地方的 clone（使用者的 Windows 電腦）已經和 GitHub 對不上。在那裡直接 `git pull` 會把新舊歷史混在一起：請重新 clone，或執行 `git fetch origin` 再執行 `git reset --hard origin/main`（會丟掉本機的修改）。
- GitHub 可能還會依 SHA 顯示舊的 commit（例如從 PR #1 的強制推送紀錄點進去），直到 GitHub 自己清理為止；要徹底刪除得請 GitHub Support 處理。
- Stop hook 只看得到還沒 commit 的變更：同一回合內已經 commit 的工作不會被檢查。而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **合併 pull request。** 執行 `gh pr list`。問使用者要不要合併（合併由使用者決定）：先合併 #1，再合併 `docs/english-versions` 那一個；或只合併後者，因為它也包含 #1 的 commit。合併後切回 `main` 並 pull。使用者確認改寫後的歷史沒問題後，可以刪掉 `.git/backup-before-rewrite.bundle`（先問過使用者）。
2. **Windows 編譯（第 5 階段）。** 先讓 Windows 電腦上的 clone 對上改寫後的歷史（見「卡關點／已知問題」）。然後問使用者在 Windows 10 上編譯的結果。步驟在 docs/windows-build.md；編譯錯誤會指到 `src-tauri/src/desktop/win.rs`。接著和使用者一起跑完計畫書附錄 B，並把 `scripts/measure-mem.ps1` 的數字記到計畫書附錄 H。
3. **macOS 測試（第 3～4 階段，計畫書附錄 A）。** 請使用者測試：便條右鍵選單（粗體、設定連結、移除連結、紙張顏色；在 `src-tauri/src/commands.rs` 的 `show_note_menu` 建立）；點連結會開瀏覽器；系統匣選單（便條背景不透明度、隱藏全部／顯示全部、開機時啟動；`src-tauri/src/tray.rs`）；24 小時常駐（`scripts/measure-mem.sh deskpebble 60`，記憶體不應該持續成長）。修正沒通過的項目；結果記到計畫書附錄 G。
4. **兩邊都通過後，** 由使用者決定接下來做什麼（第二版候選：重複事件、到時間提醒、`.ics` 匯入匯出）。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5 分鐘。
