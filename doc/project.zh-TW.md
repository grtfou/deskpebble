# DeskPebble：專案說明

[English](project.md) | 繁體中文

DeskPebble 是什麼、在這個專案工作的規則，以及程式的架構。目前的工作狀態請看 [handoff.zh-TW.md](handoff.zh-TW.md)。AI 開始和收尾一項任務的方式寫在 CLAUDE.md。

## 目標

一個住在桌面上的小程式，只做兩件事：

- **月曆。** 點日期可以新增事件。有事件的日期會顯示小點，或事件類別的徽章；滑鼠移到日期上會顯示當天的事件。
- **便條紙。** 有紙色、粗體字和可以點的連結。

兩者都可以拖曳、調整大小，然後鎖定位置。它們在桌面圖示之上、所有一般視窗之下。程式整天開著，所以**低資源是第一優先**。

平台：macOS（Intel）和 Windows 10。只給使用者自己用：不同步、不簽章或公證、不對外發佈。

## 第一版範圍

- 日曆：單月，週日為一週的第一天，左側顯示週數（包含 1 月 1 日的那一週是第 1 週），今天標亮，可切換上一月、下一月，點標題回到本月。固定一套深色外觀，透明度可調。
- 事件：標題（必填）、時間（選填）、備註（選填）、類別（選填）；一天可以有多筆。
- 類別：11 個固定類別（重要、假日、旅行、遊玩、派對、醫療、商務、工作、待辦、購物、個人），各自是一個類別顏色的圓形徽章配白色圖案（自己畫的內嵌 SVG）。月曆保留日期數字，把當天第一個類別（依上面的順序）的徽章放在格子右上角，當天還有其他類別時，徽章下方加「+」；事件都沒有類別的日期維持圓點。浮窗和事件編輯視窗在每個事件前面顯示徽章。
- 連續事件和循環事件（每月或每年）；一個事件可以同時是兩者。各只存一筆，每一天都顯示，修改和刪除一律整筆。循環事件從第一天起顯示；那個月沒有這一天時（31 日，或 2 月 29 日），顯示在該月最後一天。
- 事件總覽，從選單開啟：列出每個事件的日期和標題；點事件可以修改，點垃圾桶（要點兩下）可以刪除；不能新增。每月循環的事件獨立一區放最上面（依日期），接著是每年循環的（1 月到 12 月），其他事件在下面，依到期日由晚到早。
- Hover 浮窗：自己做的視窗，不用系統內建的提示；約 0.3 秒後出現。
- 成功提示框：新增、修改、刪除事件後，在動作所在視窗（編輯視窗或事件總覽；匯出、匯入和復原之後也會出現）的正中央，以深色圓角框顯示打勾和「已新增事件」、「已儲存變更」或「已刪除事件」；約 1.2 秒後花 0.3 秒淡出；點擊會穿過它。它用 hover 浮窗的視窗。
- 事件編輯視窗有還沒儲存的文字時：關閉、換到另一天或另一個事件之前，先在底部用一列詢問（儲存、放棄、繼續編輯）。
- 便條：可以開很多張，一張一個視窗；新便條出現在日曆旁邊（右邊，放不下改左邊、下面、上面；那裡已經有便條就錯開 30 px；一定在日曆所在的螢幕上）；沒有標題欄位（要標題就用粗體）；8 種紙色；粗體和連結（只接受 `http`、`https`、`mailto`）；貼上一律變成純文字；自動存檔，存不了的時候（超過 100,000 字，或檔案寫不進去）底部顯示一行紅字；刪除前會先詢問。
- 共通：鎖定位置；日曆和便條的背景透明度分開設定；系統匣選單（macOS 選單列、Windows 通知區），在日曆上按右鍵也會出現；開機時啟動；「About」（DeskPebble 的圖示、名稱、版本號碼、編譯日期；只在系統匣圖示的選單裡）。沒有設定視窗。
- 匯出與匯入（docs/implementation-plan.md 第 10 階段），從選單開啟：所有資料存成一個加密檔案（`.dpbackup`，密碼至少 12 個字），當備份或拿到另一台裝置。匯入可以合併（補上這裡沒有的；兩邊都有的，保留最後修改的）或取代全部，上次匯入可以復原一次。
- 台灣和日本的國定假日（docs/implementation-plan.md 第 9 階段）：只標有放假的日子，日期數字下面一條紅線（台灣）或藍線（日本），台灣的數字也變紅；名稱在 hover 浮窗；還沒公告的年份照規則推算，到 2050 年；選單裡的「國定假日」有兩國各自的開關和「立即更新」；更新失敗時，用系統對話框說明原因。

第一版不做：農曆、深淺色主題、同步、便條的斜體／底線／清單。
第二版候選：每週的循環事件、到時間提醒、`.ics` 匯入匯出、便條的勾選框（匯入的清單照原樣顯示成文字 `- [ ] `）。

## 規則

**和使用者合作**
- 使用者用繁體中文溝通。用繁體中文回覆。
- 先規劃再寫程式：討論、把計畫寫下來、取得使用者同意，然後才實作。
- 產品決定由使用者做。每個已同意的決定都要記在這份文件，以及 docs/implementation-plan.md 的決策紀錄。

**文件**
- 每份文件都有英文版（`name.md`）和繁體中文版（`name.zh-TW.md`），內容相同。先寫英文版，再寫中文版。AI 只讀英文版。
- App 的介面是繁體中文。英文文件引用介面文字時，先寫中文，再附上意思：「鎖定位置」(Lock position)。

**Git**
- Commit、merge commit 和 pull request：英文標題、繁體中文內文。
- 任何進到 git 的東西（檔案、程式註解、commit 訊息、PR 內容）都不能提到商業產品或其他 App 的名字。用 DeskPebble 自己的話描述，不要寫「像 X 一樣」。編譯需要的平台和工具名稱可以用（Windows、macOS、WebView2、Visual Studio Build Tools、Xcode Command Line Tools、字型名稱）。每次 commit 前用 `git grep -i` 檢查。
- `main` 是預設分支。遠端：`github.com/grtfou/deskpebble`。

**測試**
- 手動測試要用桌面上真正的程式視窗（`/Applications/DeskPebble.app`，或編譯後的 `src-tauri/target/release/bundle/macos/DeskPebble.app`）。不要在 Claude App 的瀏覽器窗格裡測試：窗格只會打開原始的 HTML 檔，裡面的程式不會執行。
- 測試時加上 `--data-dir=<資料夾>`，才不會動到使用者真正的資料。使用者自己在 `/Applications` 的那一份用的是真正的資料。
- 程式模擬的滑鼠事件重現不了跟輸入速率有關的問題，只有使用者真正的滑鼠可以。
- AI 的工具無法操作原生選單（便條和日曆的右鍵選單、系統匣選單）。這些項目留給使用者確認，並列在 doc/handoff.md 裡。
- Windows 版在使用者的 Windows 10 電腦上編譯，不從 Mac 交叉編譯。

## 架構

Tauri 2（Rust）＋ TypeScript ＋ Vite。前端不用框架，因為每個視窗都會各自載入一份。App 識別碼：`com.deskpebble.desktop`。

**視窗。** 每個視窗都是一個獨立的 WebView 程序（在 macOS 上每個約多 8.5 MB），所以常駐的只有日曆和便條：

| 視窗 | 存在時間 |
|---|---|
| `calendar` | 一直開著 |
| `note-<id>` | 一直開著，一張便條一個 |
| `tooltip`（hover 浮窗、成功提示框） | 第一次 hover 或提示框時建立，之後隱藏、重複使用 |
| `editor`（事件編輯視窗） | 點日期時建立，關閉就銷毀 |
| `overview`（事件總覽） | 從選單開啟時建立，關閉就銷毀 |
| `transfer`（匯出與匯入） | 從選單開啟時建立，關閉就銷毀 |

日曆或便條視窗如果意外被關掉（不是刪除、也不是結束程式），約 2 秒後會自動重建。啟動之後，一次只建立一個視窗（`window_manager::building`，絕不在主執行緒上鎖）。

**資料流。** 資料只有 Rust 端的那一份（`state.rs`）。網頁透過 Tauri command 讀寫（`src/shared/api.ts` → `commands.rs`），不直接碰檔案。資料改變後，Rust 發出事件，讓相關的視窗重畫。使用者輸入的內容（事件、便條文字）經過 `AppState::try_update`：檔案寫不進去時，會復原這次修改，並把錯誤告訴網頁。匯入會一次更換事件、便條和設定（`AppState::change_everything`，只有這裡會同時鎖住它們之中的多個）。

**資料檔。** 放在 App 的資料夾（macOS `~/Library/Application Support/com.deskpebble.desktop/`，Windows `%APPDATA%\com.deskpebble.desktop\`）：`events.json`、`notes.json`、`settings.json`、`holidays.json`（從政府網站抓來的國定假日；沒有這個檔案時用內建的資料），每個都有 `schemaVersion` 和版本升級的轉換；另外有 `before-import.json`（上次匯入之前的資料，復原後就刪除）。
- 寫檔時先寫進 `*.tmp`，寫到磁碟後再改名蓋過原檔（Windows 上改名失敗會重試，最多 0.2 秒）。
- 每次啟動後第一次寫檔前，先把原檔複製成 `*.bak`。讀不了的檔案改名成 `*.broken-<時間>` 保留，改用 `.bak`。
- 位置：`x`、`y` 是實體像素；`width`、`height` 是邏輯像素。日期是本地日期字串，不做時區換算。移動視窗一律用 `desktop::move_window`，要給它目的地螢幕的縮放比例：macOS 用的是邏輯像素。
- `events.json` 是第 4 版：第 2 版加入 `category`（類別代號，或 `null`），第 3 版加入 `endDate`（最後一天，或 `null`）和 `repeat`（`"yearly"`，或 `null`），第 4 版加入 `repeat: "monthly"` 和 `notify`；`date` 是第一天。`notes.json` 是第 2 版，加入 `hideFromWidget`。`notify` 和 `hideFromWidget` 是為了匯出檔案而保留的，DeskPebble 自己不使用。讀到較舊的檔案時會先升級。舊版 DeskPebble 不接受較新的檔案（會把它另存成 `*.broken-<時間>`，改用 `.bak`）。
- 事件顯示在哪些天，只由 `occurrences.rs` 計算；月曆、編輯視窗的列表和浮窗都問它。
- 哪些天是國定假日，只由 `holidays/` 決定：每一國的每一年，先用抓來的資料，沒有就用編進程式的官方檔案（2026、2027 年，`holidays/data/`），再沒有就照法律的規則推算（`rules.rs`，到 2050 年）。假日不會寫進 `events.json`。
- 匯入接受什麼內容，只由 `transfer/snapshot.rs` 決定：外來的檔案不可信任，所以每個欄位都檢查。匯出也通過同樣的檢查，才不會做出無法匯入的檔案。匯入絕不改變位置、鎖定和日曆大小。
- 視窗的標題列如果不在任何螢幕上（例如外接螢幕拔掉了），啟動時和按「顯示全部」時會移回主螢幕。

**便條格式。** Markdown 的一部分：`**粗體**`、`[文字](網址)`、單獨的網址顯示成連結、換行，跳脫字元 `\*`、`\[`、`\]`、`\\`，以及 `https\://…`，代表不是連結的網址（用過「移除連結」；編輯區裡是 `<span data-plain-url>`）。行首的清單記號（`- [ ] `、`- [x] `、`- `，以及代表「不是清單」的 `\- `）照原樣顯示和儲存：不加跳脫字元，也不會變粗體。編輯區是 `contenteditable`；`src/shared/markdown.ts` 把 DOM 整理成「一行行的文字片段」，所以 WebKit（macOS）和 Chromium（Windows）存出來的內容一樣。

**桌面層**（`src-tauri/src/desktop/`）
- macOS（`macos.rs`）：Accessory 類型的 App（不出現在 Dock 和 Cmd+Tab）；視窗層級在桌面圖示的上一層；每個桌面空間都顯示，Mission Control 不會把它推開。沒有在組字時，滑鼠事件不經過輸入法（修正了使用 1000 Hz 滑鼠和第三方輸入法時，選取文字延遲好幾秒的問題）。另外加了一個滑鼠追蹤區域，讓程式在背景時 hover 也有效。透明視窗需要開啟 `macOSPrivateApi`。程式有自己的選單（`tray::app_menu`），不會顯示，但提供視窗的快捷鍵（⌘Q 和選單列的「結束」一樣、⌘W、編輯用的按鍵）。
- Windows（`win.rs`，2026-12-18 已在 Windows 10 上編譯並測試）：`WS_EX_TOOLWINDOW`（不出現在工作列和 Alt+Tab），每次顯示、隱藏、鎖定、解鎖之後都要重設，因為視窗函式庫這時會寫入自己的樣式（`make_tool_window`）；擁有者設成桌面視窗（Progman），按 Win+D 不會被藏起來，檔案總管重新啟動後會重設；備案：桌面變成前景時，把視窗重新顯示出來；視窗沒有焦點時，WebView2 切換成低記憶體模式。
- Windows 安裝程式（`windows/hooks.nsh`）：複製檔案前（以及解除安裝前），用 `--quit` 啟動已安裝的程式，讓執行中的那份照選單的方式結束，並等它結束（最多 5 秒，再等 3 秒給 WebView2）。不這樣做的話，安裝程式自己的檢查會讓執行中的程式立刻退出，便條最後半秒打的字不會存。
- Windows 不安裝直接使用（使用者選的，2026-12-22）：同一個 `deskpebble.exe`，用 `--no-bundle` 編譯，複製到任何資料夾。沒有專用的程式碼：資料仍在 `%APPDATA%`，和安裝版共用。考慮過把資料放在程式旁邊，沒有選。

**程式碼結構**

```
src/                前端，一個視窗一個資料夾：calendar/ note/ editor/ overview/ transfer/ tooltip/
src/shared/         api.ts（command）、dates.ts（月曆格、週數、日期範圍）、
                    markdown.ts（便條格式）、frame.ts（拖曳、調整大小、鎖定的介面）、
                    categories.ts（事件類別：名稱、顏色、SVG 徽章）、
                    holidays.ts（國定假日的標記和文字）、
                    errors.ts、theme.css
src-tauri/src/      main.rs（啟動、外掛）、model.rs（資料結構、輸入檢查）、
                    occurrences.rs（事件顯示在哪些天、總覽的順序）、
                    holidays/（國定假日：mod.rs 決定哪些天、什麼時候更新；
                    rules.rs 法律規則、2026～2050 年的表格；source.rs 抓取和檢查；
                    data/ 官方檔案，data/test/ 只給測試用）、
                    transfer/（匯出與匯入：mod.rs 流程和復原；
                    sealed.rs 加密檔案；snapshot.rs 內容、檢查、合併）、
                    state.rs（記憶體中的資料）、store.rs（JSON 檔）、commands.rs、
                    window_manager.rs（日曆和便條視窗、位置、鎖定）、
                    popups.rs（事件編輯視窗、事件總覽、匯出與匯入、hover 浮窗和提示框）、
                    tray.rs、
                    applog.rs（紀錄檔）、stall.rs（記下建立視窗時卡在哪一步）、
                    desktop/（mod.rs、macos.rs、win.rs）
src-tauri/windows/  hooks.nsh：Windows 安裝程式的額外步驟
src-tauri/Info.plist  macOS：宣告 App 是繁體中文，系統提供的部分（日期選擇器）才會顯示中文
tests/              前端單元測試（Node 內建的測試工具）
scripts/            measure-mem.sh ＋ memreport.swift（macOS）、measure-mem.ps1（Windows）
doc/                project.md、handoff.md（給 AI 看），每份都附 .zh-TW.md 中文版
docs/               計畫書、Windows 編譯步驟、入門教學
.claude/            settings.json ＋ hooks/check-docs.sh（Stop hook，見 CLAUDE.md）
.gitattributes      讓 git 原封不動保存政府公布的假日檔案
```

release 版一發生 panic 就會整個結束（`panic = "abort"`），所以讀取抓來或匯入的檔案的程式碼要回傳錯誤，絕不能 panic。

外掛：single-instance、autostart、opener、dialog，加上 Tauri 內建的系統匣圖示。視窗位置存在我們自己的資料檔，不用 window-state 外掛。

**錯誤紀錄。** Rust 的錯誤（`log_error!`）和網頁的錯誤都寫進 `deskpebble.log`（macOS `~/Library/Logs/com.deskpebble.desktop/`，Windows `%LOCALAPPDATA%\com.deskpebble.desktop\logs\`）。超過 256 KB 就重新開始。release 版沒有主控台。建立事件編輯視窗或 hover 浮窗超過 5 秒還沒完成時，紀錄檔會寫下停在哪一步（`stall.rs`）。

**資源。** 事件驅動，不輪詢：唯一的計時器是換日檢查，最多每小時一次。閒置時沒有動畫。不載入網路資源（CSP `default-src 'self'`）。唯一的例外，是 2026-12-26 為國定假日同意的：只有 Rust（頁面不行）可以連 `data.gov.tw`、`www.dgpa.gov.tw` 和 `www8.cao.go.jp`，而且只在使用者按「立即更新」，或到了 11、12 月的更新日時（這時會先等 60 秒，讓剛登入時網路來得及連上）。只有 `holidays/source.rs` 會連網，用的是系統內建的 `curl`（只用 https、不轉址）。release 版以縮小體積為目標最佳化。
macOS 的目標（日曆 ＋ 5 張便條、閒置）：所有程序加總記憶體 ≤ 110 MB、CPU ≈ 0%（≤ 0.1%）、2 秒內顯示所有視窗、24 小時沒有持續成長。Windows：記錄數字；記憶體超過 250 MB 再處理。

**參數：** `--quit`（結束執行中的那一份，然後自己也結束；沒有程式在執行時不會開任何視窗）。

**診斷用參數：** `--data-dir=<資料夾>`、`--spike-debug`（顯示畫面和事件統計）、`--spike-normal-level`（一般視窗層級）、`--spike-ime-mouse`（滑鼠事件照舊經過輸入法）、`--spike-normal-memory`（Windows：不用 WebView2 低記憶體模式）、`--spike-no-desktop-owner`（Windows：只用備案）。

**版本號碼：** 0.5.0。要更改時：`package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`、兩個 lock 檔，以及 docs/windows-build.md 和 docs/guide/build-windows.md 裡的安裝檔檔名。「About」的編譯日期來自 `src-tauri/build.rs`。

## 指令

```bash
npm ci                                  # 安裝前端套件
npm test                                # 前端測試
cd src-tauri && cargo test && cd ..     # Rust 測試
npm run tauri build -- --bundles app    # macOS：做出 DeskPebble.app
npm run tauri build -- --bundles nsis   # Windows：做出安裝檔
npm run tauri build -- --no-bundle      # Windows：只做出 deskpebble.exe（不安裝直接使用）
scripts/measure-mem.sh deskpebble 60    # macOS：量 60 秒的記憶體和 CPU
```

## 其他文件

下列每份文件都另有繁體中文版（`name.zh-TW.md`）。這些文件原本用中文寫成，英文版在 2026-12-15 補上。

- README.md：DeskPebble 是什麼、下列文件的連結、開發者指令。
- docs/implementation-plan.md：完整設計、決策紀錄、手動測試清單（附錄 A 是 macOS、B 是 Windows），以及每個階段和程式碼審查的結果（附錄 C～O）。
- docs/windows-build.md：在 Windows 10 上編譯、測試和回報的步驟。
- docs/guide/：入門教學（using.md、build-mac.md、build-windows.md）。
