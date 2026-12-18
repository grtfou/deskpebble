# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-18 11:49（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`，92bb18e）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- macOS 上的測試全部通過（2026-12-16）：Rust 36 項（`cargo test`）、前端 34 項（`npm test`）。
- macOS：使用者已在實際程式中確認全部項目，24 小時常駐也通過（計畫書附錄 G）。
- Windows 10（第 5 階段）：使用者編譯了 `main`，程式碼不用改，計畫書附錄 B 全部正常；用 `measure-mem.ps1` 量的記憶體低於 250 MB（2026-12-18，計畫書附錄 H）。**第一版完成。**
- 使用者從 `/Applications/DeskPebble.app` 執行 DeskPebble：含連結輸入框修正的版本，但沒有新的日曆預設大小（那只影響第一次啟動）。真實資料：日曆 190 × 180，1 張便條，沒有事件；`events.json` 是第 2 版。

## 本輪已完成

- macOS 第二次 24 小時常駐（計畫書附錄 G）：閒置 24.7 小時，同一個程序，沒有錯誤。合計 74.7 → 76.9 MB，主程式 34.4 → 35.3 MB（堆積使用中 12.6 → 13.0 MB），CPU 0.00%。記為通過：第一次常駐的成長是使用造成的，不是記憶體洩漏。
- 依使用者的回報，把 Windows 的結果記到計畫書附錄 H（編譯、附錄 B、記憶體低於 250 MB）；doc/project.md 不再寫 `win.rs` 從沒編譯過；計畫書的狀態列改成第一版完成。
- 這些文件透過 pull request 送到 GitHub（使用者要求的）。

## 卡關點／已知問題

- `events.json` 變成第 2 版之後（第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- AI 的工具無法操作原生選單和選單列圖示；這類測試要由使用者做。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **下一個功能。** 第一版已完成。問使用者接下來要做哪個功能（doc/project.md 裡的第二版候選：重複事件、到時間提醒、`.ics` 匯入匯出），先討論並寫進 docs/implementation-plan.md（新的階段和決策紀錄），再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
