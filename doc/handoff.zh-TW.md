# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-26 14:32（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- 第 7 階段（連續事件、循環事件、事件總覽；使用者在 2026-12-20 同意）已寫好，AI 也在測試版的實際程式中檢查過（計畫書附錄 K）。已在 2026-12-20 合併到 `main`（https://github.com/grtfou/deskpebble/pull/4 ）。使用者已在 macOS 上試用，沒有問題。**Windows 上還沒試過。**
- macOS 上測試全過（2026-12-26）：Rust 79 個（`cargo test`；另有 2 個手動執行）、前端 46 個（`npm test`）。
- Windows 安裝後卡住的修正（`--quit`、`windows/hooks.nsh`、`stall.rs`；計畫書第 7 節）和第二次程式碼審查（計畫書附錄 M）已在 2026-12-22 合併到 `main`（d9480ee，https://github.com/grtfou/deskpebble/pull/7 ，也包含第 6 號 PR）。使用者已在安裝好的程式中試過 macOS 的項目，沒有問題。**還沒在 Windows 上編譯或試過。**
- 第 8 階段（成功提示框）已在 2026-12-21 合併到 `main`（https://github.com/grtfou/deskpebble/pull/5 ）。使用者已在 macOS 的測試版試用，沒有問題。**Windows 上還沒試過。**
- 選單列選單的「About」和 0.5.0 版已在 2026-12-22 合併到 `main`（998c679，https://github.com/grtfou/deskpebble/pull/8 ）。使用者已在 macOS 上確認。**還沒在 Windows 上編譯或試過。**
- 第 9 階段（台灣和日本的國定假日；使用者在 2026-12-26 同意）已寫好，AI 檢查過，使用者也在 macOS 上試過，沒有問題（計畫書附錄 N）。已 commit 在 `feature/public-holidays` 分支，連同 2026-12-22 的 Windows 文件。更新失敗的對話框，AI 已依使用者的要求測過。**還沒 push，也還沒開 PR。Windows 上還沒試過**（只做了型別檢查）**。**
- macOS：使用者已在實際程式中確認全部項目，24 小時常駐也通過（計畫書附錄 G）。
- Windows 10（第 5 階段）：使用者編譯了 `main`，程式碼不用改，計畫書附錄 B 全部正常；用 `measure-mem.ps1` 量的記憶體低於 250 MB（2026-12-18，計畫書附錄 H）。**第一版完成。**
- 0.5.0 版（用 `main` 的 998c679 編譯）已安裝在 `/Applications/DeskPebble.app`，從 2026-12-22 14:54 開始執行；0.1.0 版在垃圾桶。剛啟動時日曆＋1 張便條：61.6 MB，5 個程序，CPU 約 0.05%；資料檔沒有改變。真實資料：日曆 190 × 180，一張便條；`events.json` 是第 3 版。

## 本輪已完成

**第 9 階段，台灣和日本的國定假日（2026-12-26）：已做好，使用者已在 macOS 上試過，已 commit 在 `feature/public-holidays`。** 設計在計畫書第 7 節，結果在附錄 N。
- `src-tauri/src/holidays/`（新）：`rules.rs` 照法律推算 2026～2050 年的假日；`source.rs` 是唯一會連網的程式碼（系統的 `curl`、三個政府網站），內容和預期不同就不採用；`mod.rs` 決定每一年用哪份資料、在 11、12 月自動更新（不同天抓到兩次相同才採用），以及執行「立即更新」。`data/`：政府公布的原始檔。
- 「立即更新」失敗時，系統對話框會逐國說明原因（連不上，或政府的資料變了、要更新 DeskPebble）。這是使用者要求的。自動更新失敗只寫進紀錄檔。
- `tray.rs`：子選單「國定假日」。`state.rs`、`model.rs`：`holidays.json`，以及 `settings.json` 裡的開關。`commands.rs`：`list_holidays`、`day_started`。`popups.rs`：只有假日、沒有事件的日子也會出現浮窗。
- `src/shared/holidays.ts`（新）、`src/calendar/`、`src/tooltip/`：底線、紅色數字、假日名稱。`src/tooltip/main.ts` 現在會等樣式載入後才量浮窗大小。
- 新的 crate：`encoding_rs`。文件：計畫書、`doc/project.md`、`docs/guide/using.md`。

**前一輪（2026-12-22）：Windows 不安裝直接使用。** 使用者選擇只用 `deskpebble.exe`，資料仍在 `%APPDATA%`（計畫書第 2 節）。只改文件，沒有改程式碼；**步驟還沒在 Windows 上試過。**
- `docs/guide/build-windows.md`：新的一節「不安裝，直接使用 DeskPebble」（用 `--no-bundle` 編譯、複製到 `C:\DeskPebble`、注意事項、從安裝版換過來、移除）、它自己的更新步驟，問題表也多一列。
- `docs/windows-build.md`（第 3 節）、`docs/guide/using.md`（第 1、9、11 節）、`README.md`、`doc/project.md`：簡短的說明。`using.md` 原本說第一次打開後資料夾可能還不存在；其實會有（`Store::open` 會建立），已改正。
- 已從程式碼確認：C++ 執行階段和 WebView2 載入器都編在 exe 裡，所以一個檔案就夠；電腦裡仍要有 WebView2 Runtime。

## 卡關點／已知問題

- **Windows：安裝後第一次開啟會卡住（2026-12-21 回報；確切機制未明；修正已寫好，還沒在 Windows 上試過）。** 在舊版執行中時安裝新版，並用安裝程式最後一頁的「執行 DeskPebble」開啟：第一次點日期就卡住；重開後一切正常。
  - 使用者的測試（2026-12-22 回報），兩個都不卡：（A）先從工作列選單結束，再安裝並勾選「執行」；（B）舊版執行中直接安裝，不勾「執行」，等一分鐘，從開始選單開。所以單是「由安裝程式啟動」不會造成問題（A），單是「舊版結束的方式」也不會（B）；看來要「舊版被安裝程式關掉」加上「很快就啟動」才會卡。B 同時改了兩件事（等待和啟動方式），是哪一個有影響還不確定。最可能但未證實的猜測：舊版留下的 WebView2 程序，用的是同一個資料夾。
  - 安裝程式怎麼關掉舊版（Tauri CLI 2.13.1 的 `process.nsh`、tao 0.38.0 的 `event_loop.rs`）：Restart Manager → `WM_ENDSESSION` → tao 立刻呼叫 `std::process::exit(0)`。我們的 `quit`（`tray.rs`）不會執行，所以也不會請便條存下最後半秒打的字。
  - `open_editor` 已經是 `async`，所以不是同步指令的死結。
- 這次審查找到兩處在 Windows 上可能互相打斷視窗建立或改動的地方（`building()`、`on_foreground`），都已修正；是否和上面的卡住有關，還不知道。
- `events.json` 變成第 3 版之後（在第 7 階段的版本第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- AI 的工具無法在背景操作原生選單；這類測試要由使用者做。使用者同意全螢幕控制時，可以用加上 `--spike-normal-level` 啟動的測試版檢查日曆的右鍵選單（日曆在桌面層時，點擊會被當成點到 Finder）。用另一個識別碼編譯的測試版可以和使用者的 DeskPebble 同時執行：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`，啟動時加上 `--data-dir=<資料夾>`。
- 2026-12-26 這次，computer-use 工具找不到新編譯的測試版，shell 也沒有錄製螢幕的權限，所以 AI 拍不到程式的畫面，改用一個小的 WebKit 程式畫出編譯好的頁面（計畫書附錄 N）。
- 還沒回答的問題（2026-12-26 問過使用者）：自動更新到 12 月底都沒成功時，也要跳出對話框嗎？現在這種失敗只寫進紀錄檔。AI 建議要。如果要：先寫進計畫書，再改 `src-tauri/src/holidays/mod.rs` 的 `day_started` 和 `update`。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **第 9 階段：push `feature/public-holidays` 並開 PR**，等使用者同意（macOS 上已經沒有要檢查的；計畫書附錄 N）。合併之後，使用者要求時才安裝到 `/Applications`。需要讓更新失敗時，這樣啟動測試版：`open -n --env https_proxy=http://127.0.0.1:9 <程式> --args --data-dir=<資料夾>`；程式碼是 `src-tauri/src/holidays/mod.rs` 的 `update` 和 `failure_text`。
2. **在 Windows 上試不安裝的做法，連同第 7、8、9 階段和「About」。** 打開 docs/guide/build-windows.md 的「Use DeskPebble without installing」（不安裝，直接使用）：使用者在 Windows 電腦上照著做，步驟和實際不同的地方就改正。再用這個版本檢查計畫書附錄 B 的日曆部分（含提示框），以及「About」（選單、對話框、圖示；`src-tauri/src/desktop/win.rs` 的 `show_info`）；日期欄的版面問題會在 `src/editor/editor.css`，提示框的在 `src/tooltip/tooltip.css`。
3. **試 Windows 卡住的修正**（只有用安裝檔時才需要）。使用者在 Windows 上編譯（用 `main`），從選單結束舊版後安裝；接著在新版執行中再安裝三次，每次都勾最後一頁的「執行」並點日期。第一次安裝是從 0.1.0 更新到 0.5.0：在提到舊版的那一頁選「Do not uninstall」（不要解除安裝；見 docs/windows-build.md）。如果安裝檔編譯失敗，打開 `src-tauri/windows/hooks.nsh`；如果還是會卡，在 `deskpebble.log` 找「not done after 5 s」，再打開 `src-tauri/src/popups.rs` 對應的那一步。接著試計畫書附錄 M 的 Windows 項目（Win+D、不會最大化；`src-tauri/src/desktop/win.rs`）。
4. **下一個功能。** 由使用者選擇（第二版候選：每月和每週的循環事件、到時間提醒、`.ics` 匯入匯出）；先討論並寫進 docs/implementation-plan.md，再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
- 可以在這台 Mac 上檢查 Windows 程式的型別（約 3 分鐘；不是編譯出程式）：在 `src-tauri` 執行 `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<repo 外的資料夾> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`，並在 `PATH` 放一個代用的 `llvm-rc`，它只要建立 `/fo` 後面指定的檔案。
