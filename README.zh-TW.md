# DeskPebble

[English](README.md) | 繁體中文

DeskPebble 是放在電腦桌面上的小工具，只做兩件事：

- **月曆**：看日期，也可以在某一天記下要做的事（叫做「事件」）。
- **便條紙**：寫下提醒。可以換顏色、把字變**粗體**，也可以放能點開的網址。

月曆和便條都貼在桌面上，不會擋住你正在用的視窗。你可以把它們拖到喜歡的位置，再鎖住，它們就不會被拖走。DeskPebble 用的電腦資源很少，一直開著也沒關係。

可以在這些電腦上使用：

- **macOS**：在 Intel 晶片的 Mac 上測試過。
- **Windows 10**：第一版可以使用；最新的功能還沒在上面試過。

## 說明文件

| 我想要… | 請看 |
|---|---|
| 學會怎麼用 DeskPebble | [使用說明](docs/guide/using.zh-TW.md) |
| 在 Mac 上自己做出 DeskPebble | [在 Mac 上編譯](docs/guide/build-mac.zh-TW.md) |
| 在 Windows 10 上自己做出 DeskPebble | [在 Windows 10 上編譯](docs/guide/build-windows.zh-TW.md) |
| 在 Windows 10 上做完整測試、回報結果 | [Windows 測試清單](docs/windows-build.zh-TW.md) |
| 了解程式是怎麼設計的 | [專案說明](doc/project.zh-TW.md)（精簡）、[實作計畫書](docs/implementation-plan.zh-TW.md)（所有細節） |

「編譯」的意思是：把程式碼（寫給人看的文字）變成電腦可以直接執行的程式。DeskPebble 沒有現成的安裝檔可以下載，要照上面的教學自己編譯。

## 給開發者

在專案資料夾裡執行：

```bash
npm ci                                  # 安裝前端套件
npm test                                # 前端測試
cd src-tauri && cargo test && cd ..     # Rust 測試
npm run tauri build -- --bundles app    # macOS：做出 DeskPebble.app
npm run tauri build -- --bundles nsis   # Windows：做出安裝檔
npm run tauri build -- --no-bundle      # Windows：只做出 deskpebble.exe，不安裝直接使用
```

技術：Tauri 2（Rust）＋ TypeScript ＋ Vite，前端沒有使用框架。
