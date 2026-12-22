# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-22 13:18（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- 第 7 階段（連續事件、循環事件、事件總覽；使用者在 2026-12-20 同意）已寫好，AI 也在測試版的實際程式中檢查過（計畫書附錄 K）。已在 2026-12-20 合併到 `main`（https://github.com/grtfou/deskpebble/pull/4 ）。使用者已在 macOS 上試用，沒有問題。**Windows 上還沒試過。**
- macOS 上測試全過（2026-12-22）：Rust 58 個（`cargo test`）、前端 42 個（`npm test`）。
- Windows 安裝後卡住的修正（`--quit`、`windows/hooks.nsh`、`stall.rs`；計畫書第 7 節）已 commit 在 `fix/windows-install-hang`（c06bcb9），開了往 `main` 的 PR，還沒合併。**還沒在 Windows 上編譯或試過。**
- 第 8 階段（成功提示框）已在 2026-12-21 合併到 `main`（https://github.com/grtfou/deskpebble/pull/5 ）。使用者已在 macOS 的測試版試用，沒有問題。**Windows 上還沒試過。**
- macOS：使用者已在實際程式中確認全部項目，24 小時常駐也通過（計畫書附錄 G）。
- Windows 10（第 5 階段）：使用者編譯了 `main`，程式碼不用改，計畫書附錄 B 全部正常；用 `measure-mem.ps1` 量的記憶體低於 250 MB（2026-12-18，計畫書附錄 H）。**第一版完成。**
- 第 8 階段的版本（`main` 的 8b85963）已安裝在 `/Applications/DeskPebble.app`，從 2026-12-21 11:12 開始執行；第 7 階段的舊版在垃圾桶。啟動後日曆＋1 張便條：51.9 MB，5 個程序，CPU 約 0.05%。真實資料：日曆 190 × 180，一張便條；`events.json` 是第 3 版。

## 本輪已完成

使用者要求的第二次全面程式碼審查，以及使用者選定的三種行為（計畫書第 7 節和附錄 M：問題、設計、檢查）。在 `fix/second-review` 分支，從 `fix/windows-install-hang` 接著做，所以也包含那個修正；有自己的往 `main` 的 PR。還沒裝進 `/Applications`。
- `tray.rs`（`app_menu`）、`main.rs`：macOS 改用自己的程式選單，⌘Q 會先存便條，⌘H 沒有作用；`RunEvent::Reopen` 會顯示隱藏的視窗。
- `window_manager.rs`：日曆和便條不能最大化；`building()` 讓視窗一次只建立一個；最小化時的位置不儲存。
- `popups.rs`、`src/editor/main.ts`：編輯視窗的網頁自己詢問要顯示哪一天（`editor_target`）；一次只處理一個儲存或刪除。
- `state.rs`（`try_update`）、`commands.rs`：寫不進檔案的修改會復原並回報。`store.rs`：讀取會重試；無法另存的檔案，啟動時不會被蓋掉。
- `desktop/win.rs`：`on_foreground` 先放開鎖再改動視窗。**沒有編譯過。**
- `model.rs`（擋下 1000 年以前的年份）、`src/note/main.ts`、`src/shared/markdown.ts`（以「)」結尾的網址）、`src/tooltip/`。

- 使用者選的三項：`src/editor/` 在丟掉未儲存的文字前，用一列詢問（`leaveForm`；存檔進行中時，先記在 `next`），視窗標題改由網頁設定（`popups.rs` 的 `editor_shows`）；`src/note/` 在存檔失敗時顯示一行紅字；對純網址用「移除連結」會一直有效，存成 `https\://…`（`markdown.ts` 的 `plain`）。連結框不再被鎖定按鈕蓋住。

## 卡關點／已知問題

- **Windows：安裝後第一次開啟會卡住（2026-12-21 回報；確切機制未明；修正已寫好，還沒在 Windows 上試過）。** 在舊版執行中時安裝新版，並用安裝程式最後一頁的「執行 DeskPebble」開啟：第一次點日期就卡住；重開後一切正常。
  - 使用者的測試（2026-12-22 回報），兩個都不卡：（A）先從工作列選單結束，再安裝並勾選「執行」；（B）舊版執行中直接安裝，不勾「執行」，等一分鐘，從開始選單開。所以單是「由安裝程式啟動」不會造成問題（A），單是「舊版結束的方式」也不會（B）；看來要「舊版被安裝程式關掉」加上「很快就啟動」才會卡。B 同時改了兩件事（等待和啟動方式），是哪一個有影響還不確定。最可能但未證實的猜測：舊版留下的 WebView2 程序，用的是同一個資料夾。
  - 安裝程式怎麼關掉舊版（Tauri CLI 2.13.1 的 `process.nsh`、tao 0.38.0 的 `event_loop.rs`）：Restart Manager → `WM_ENDSESSION` → tao 立刻呼叫 `std::process::exit(0)`。我們的 `quit`（`tray.rs`）不會執行，所以也不會請便條存下最後半秒打的字。
  - `open_editor` 已經是 `async`，所以不是同步指令的死結。
- 這次審查找到兩處在 Windows 上可能互相打斷視窗建立或改動的地方（`building()`、`on_foreground`），都已修正；是否和上面的卡住有關，還不知道。
- 還沒在實際程式中檢查：`RunEvent::Reopen`、hover 浮窗裡長網址的換行、⌘W 和編輯用的快捷鍵，以及右鍵選單的「移除連結」（見計畫書附錄 M「需要你確認」）。
- `events.json` 變成第 3 版之後（在第 7 階段的版本第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- AI 的工具無法在背景操作原生選單；這類測試要由使用者做。使用者同意全螢幕控制時，可以用加上 `--spike-normal-level` 啟動的測試版檢查日曆的右鍵選單（日曆在桌面層時，點擊會被當成點到 Finder）。用另一個識別碼編譯的測試版可以和使用者的 DeskPebble 同時執行：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`，啟動時加上 `--data-dir=<資料夾>`。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **試 Windows 卡住的修正。** 使用者在 Windows 上編譯（`fix/second-review` 分支，兩項修正都在裡面；合併後用 `main`），從選單結束舊版後安裝；接著在新版執行中再安裝三次，每次都勾最後一頁的「執行」並點日期。如果安裝檔編譯失敗，打開 `src-tauri/windows/hooks.nsh`；如果還是會卡，在 `deskpebble.log` 找「not done after 5 s」，再打開 `src-tauri/src/popups.rs` 對應的那一步。
2. **合併和安裝。** 使用者合併兩個 PR（先後都可以），並決定是否把新版裝進 `/Applications`，再照計畫書附錄 M 的「需要你確認」逐項試；詢問列的問題會在 `src/editor/main.ts`，純文字網址的在 `src/note/main.ts`。
3. **Windows 上的第 7、8 階段。** 使用者在 Windows 10 電腦上拉取 `main` 並編譯（docs/windows-build.md），再檢查計畫書附錄 B 的日曆部分（含提示框）；日期欄的版面問題會在 `src/editor/editor.css`，提示框的在 `src/tooltip/tooltip.css`。
4. **下一個功能。** 由使用者選擇（第二版候選：每月和每週的循環事件、到時間提醒、`.ics` 匯入匯出）；先討論並寫進 docs/implementation-plan.md，再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
