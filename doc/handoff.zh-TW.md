# DeskPebble：交接

[English](handoff.md) | 繁體中文

目前的工作狀態，給下一個接手的 AI。怎麼讀、怎麼更新寫在 CLAUDE.md。保持簡短、只寫目前的狀況：「本輪已完成」每次都整段換掉，不再重要的內容就刪掉。

**最後更新：** 2026-12-22 14:47（UTC+8）

## 目前狀況

- docs/implementation-plan.md 的第 0～6 階段都已實作，也在 GitHub 上（`main`）。第 6 階段：新便條放在日曆旁邊、事件類別、日曆的右鍵選單（細節在計畫書附錄 J）。
- 第 7 階段（連續事件、循環事件、事件總覽；使用者在 2026-12-20 同意）已寫好，AI 也在測試版的實際程式中檢查過（計畫書附錄 K）。已在 2026-12-20 合併到 `main`（https://github.com/grtfou/deskpebble/pull/4 ）。使用者已在 macOS 上試用，沒有問題。**Windows 上還沒試過。**
- macOS 上測試全過（2026-12-22）：Rust 59 個（`cargo test`）、前端 42 個（`npm test`）。
- Windows 安裝後卡住的修正（`--quit`、`windows/hooks.nsh`、`stall.rs`；計畫書第 7 節）和第二次程式碼審查（計畫書附錄 M）已在 2026-12-22 合併到 `main`（d9480ee，https://github.com/grtfou/deskpebble/pull/7 ，也包含第 6 號 PR）。使用者已在安裝好的程式中試過 macOS 的項目，沒有問題。**還沒在 Windows 上編譯或試過。**
- 第 8 階段（成功提示框）已在 2026-12-21 合併到 `main`（https://github.com/grtfou/deskpebble/pull/5 ）。使用者已在 macOS 的測試版試用，沒有問題。**Windows 上還沒試過。**
- macOS：使用者已在實際程式中確認全部項目，24 小時常駐也通過（計畫書附錄 G）。
- Windows 10（第 5 階段）：使用者編譯了 `main`，程式碼不用改，計畫書附錄 B 全部正常；用 `measure-mem.ps1` 量的記憶體低於 250 MB（2026-12-18，計畫書附錄 H）。**第一版完成。**
- bc64e38 的版本（內容和 `main` 的 d9480ee 相同）已安裝在 `/Applications/DeskPebble.app`，從 2026-12-22 13:43 開始執行；第 8 階段的舊版在垃圾桶。啟動後日曆＋1 張便條：53.6 MB，5 個程序，CPU 約 0.03%；資料檔沒有改變。真實資料：日曆 190 × 180，一張便條；`events.json` 是第 3 版。

## 本輪已完成

選單列圖示的選單加上「About」，版本號碼改成 0.5.0（都是使用者要求的；計畫書第 7 節〈選單列選單的「About」〉）。**在分支 `feature/about-menu`，還沒合併到 `main`。**
- `src-tauri/src/tray.rs`：`build_menu(app, with_about)` 只在選單列圖示的選單加上 `tray:about`，位於「開機時啟動」上面；日曆的右鍵選單沒有。`show_about` 在另一個執行緒顯示名稱、版本號碼（來自 `tauri.conf.json`）和編譯日期；一次只開一個。
- `src-tauri/src/desktop/`（`macos.rs` 和 `win.rs` 的 `show_info`）：有 DeskPebble 自己圖示的系統對話框；dialog 外掛只有系統的圖示。`win.rs` 通過了 Mac 上的型別檢查（見「環境備註」）；**還沒在 Windows 上編譯或試過。**
- `src-tauri/build.rs`：存下編譯的時間（`DESKPEBBLE_BUILD_TIME`）；`dist/` 有變動就會重新執行，所以每次 `tauri build` 都會更新。`src-tauri/src/model.rs`：`build_date()` 把它換算成台灣時間的日期。
- 版本號碼 0.5.0：`package.json`、`Cargo.toml`、`tauri.conf.json`、兩個 lock 檔，以及 Windows 教學裡的安裝檔檔名。

## 卡關點／已知問題

- **Windows：安裝後第一次開啟會卡住（2026-12-21 回報；確切機制未明；修正已寫好，還沒在 Windows 上試過）。** 在舊版執行中時安裝新版，並用安裝程式最後一頁的「執行 DeskPebble」開啟：第一次點日期就卡住；重開後一切正常。
  - 使用者的測試（2026-12-22 回報），兩個都不卡：（A）先從工作列選單結束，再安裝並勾選「執行」；（B）舊版執行中直接安裝，不勾「執行」，等一分鐘，從開始選單開。所以單是「由安裝程式啟動」不會造成問題（A），單是「舊版結束的方式」也不會（B）；看來要「舊版被安裝程式關掉」加上「很快就啟動」才會卡。B 同時改了兩件事（等待和啟動方式），是哪一個有影響還不確定。最可能但未證實的猜測：舊版留下的 WebView2 程序，用的是同一個資料夾。
  - 安裝程式怎麼關掉舊版（Tauri CLI 2.13.1 的 `process.nsh`、tao 0.38.0 的 `event_loop.rs`）：Restart Manager → `WM_ENDSESSION` → tao 立刻呼叫 `std::process::exit(0)`。我們的 `quit`（`tray.rs`）不會執行，所以也不會請便條存下最後半秒打的字。
  - `open_editor` 已經是 `async`，所以不是同步指令的死結。
- 這次審查找到兩處在 Windows 上可能互相打斷視窗建立或改動的地方（`building()`、`on_foreground`），都已修正；是否和上面的卡住有關，還不知道。
- `events.json` 變成第 3 版之後（在第 7 階段的版本第一次改動事件時），舊版不接受這個檔案（會另存成 `.broken-<時間>`，改用 `.bak`），所以用真實資料時不要換回舊版。
- 已經有一個 DeskPebble 在執行時，第二個會立刻結束（single-instance 外掛），所以使用者要先結束 `/Applications/DeskPebble.app`，才能啟動測試版。
- AI 的工具無法在背景操作原生選單；這類測試要由使用者做。使用者同意全螢幕控制時，可以用加上 `--spike-normal-level` 啟動的測試版檢查日曆的右鍵選單（日曆在桌面層時，點擊會被當成點到 Finder）。用另一個識別碼編譯的測試版可以和使用者的 DeskPebble 同時執行：`tauri build --bundles app --config '{"identifier":"com.deskpebble.phase7test","productName":"DeskPebbleTest"}'`，啟動時加上 `--data-dir=<資料夾>`。
- Stop hook 只看得到還沒 commit 的變更，而且只有在 `.claude/settings.json` 建立之後才開始的對話，才會載入這個 hook。

## Next Steps

1. **合併「About」和版本 0.5.0**（分支 `feature/about-menu`）：使用者同意後推送並開 pull request。使用者已在 macOS 的測試版確認選單、對話框和圖示（2026-12-22）。`/Applications` 裡還是沒有「About」的版本；使用者要求時才安裝新版。Windows 上的 `show_info`（`src-tauri/src/desktop/win.rs`）還沒試過（計畫書附錄 B）。
2. **試 Windows 卡住的修正。** 使用者在 Windows 上編譯（用 `main`），從選單結束舊版後安裝；接著在新版執行中再安裝三次，每次都勾最後一頁的「執行」並點日期。第一次安裝是從 0.1.0 更新到 0.5.0：在提到舊版的那一頁選「Do not uninstall」（不要解除安裝；見 docs/windows-build.md）。如果安裝檔編譯失敗，打開 `src-tauri/windows/hooks.nsh`；如果還是會卡，在 `deskpebble.log` 找「not done after 5 s」，再打開 `src-tauri/src/popups.rs` 對應的那一步。接著試計畫書附錄 M 的 Windows 項目（Win+D、不會最大化；`src-tauri/src/desktop/win.rs`）。
3. **Windows 上的第 7、8 階段。** 使用者用同一個版本（docs/windows-build.md）檢查計畫書附錄 B 的日曆部分（含提示框）；日期欄的版面問題會在 `src/editor/editor.css`，提示框的在 `src/tooltip/tooltip.css`。
4. **下一個功能。** 由使用者選擇（第二版候選：每月和每週的循環事件、到時間提醒、`.ics` 匯入匯出）；先討論並寫進 docs/implementation-plan.md，再寫程式。

## 環境備註（開發用的 Intel Mac）

- Rust 1.99 是 Homebrew 裝的（沒有 rustup，所以沒有 Windows 目標）、Node 24、只有 Command Line Tools（沒有 Xcode）。
- nvm 的 `npm` 和 `npx` 連結指到一個已經刪掉的資料夾。npm 要用 `node ~/.nvm/versions/node/v24.21.0/lib/node_modules/npm/bin/npm-cli.js` 執行，或改用 pnpm。`npm test` 就是 `node --test tests/*.test.ts`。`npm run tauri build` 也會直接呼叫 `npm run build`，所以要先在 `PATH` 前面放一個執行那個 `npm-cli.js` 的小 `npm` 腳本（放在 repo 外面）。
- 第一次 release 編譯約 3.5 分鐘；之後約 1.5～2 分鐘。
- 可以在這台 Mac 上檢查 Windows 程式的型別（約 3 分鐘；不是編譯出程式）：在 `src-tauri` 執行 `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<repo 外的資料夾> cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc`，並在 `PATH` 放一個代用的 `llvm-rc`，它只要建立 `/fo` 後面指定的檔案。
