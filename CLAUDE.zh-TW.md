# CLAUDE.md

[English](CLAUDE.md) | 繁體中文

給在 DeskPebble 工作的 AI 的指示。只讀英文版文件；每個 `*.zh-TW.md` 檔案是給使用者看的繁體中文版。

## 1. 開始：新的對話或新的任務

1. 在修改任何東西或回答之前，先讀 doc/project.md（目標、規則、架構）和 doc/handoff.md（目前狀態、Next Steps）。Claude Code 會從這份檔案的最後面自動載入這兩份；其他 AI 要先自己打開來讀。靜靜地讀，不用說明讀了什麼。
2. 每個對話的第一個回覆，開頭用一句話：「已讀取交接進度，目前將從 [Next Steps 第一項] 繼續」，並填入第一項 Next Step。如果使用者要求的是別的事，這句話裡仍然寫出 Next Steps 第一項，並說明會先處理使用者的要求。
3. 同一個對話裡，每次開始新任務前，再讀一次 doc/handoff.md：其他 AI 可能已經改過。
4. 如果其中一份檔案不存在，就掃描資料夾和程式碼，寫出第一版（doc/project.md：專案藍圖；doc/handoff.md：初始狀態，格式照第 3 節；每份都附 `.zh-TW.md` 中文版）。然後才開始處理使用者的任務。

## 2. 工作中

嚴格遵守 doc/project.md 裡的技術棧、架構和規則。要改變其中任何一項，先問使用者。

## 3. 收尾：每完成一項工作後

不用等使用者要求，每當完成一項功能修改、解決一個問題，或準備結束這一回合的實作時：

1. 更新 doc/handoff.md，再更新中文版 doc/handoff.zh-TW.md。保持簡短。內容必須包含：
   - **最後更新**：日期和時間（UTC+8）；
   - **本輪已完成**：改了哪些檔案，以及這些檔案的邏輯現在做什麼；
   - **卡關點／已知問題**（如果有）；
   - **Next Steps**：依優先順序排列；第一項要寫出下一個 AI 第一步該打開哪個檔案、在那裡做什麼。
2. 如果架構、資料夾結構或技術棧有變，也要更新 doc/project.md 和它的中文版。
3. 子代理（subagent）不改 doc/project.md 和 doc/handoff.md；由和使用者對話的那個 AI 來改。
4. 只改了交接文件（或其他給 AI 的文件）時，不要單獨 commit，除非使用者要求。先留著不 commit，跟下一次功能或修正的 commit 一起送出。

有一個 Stop hook（`.claude/hooks/check-docs.sh`）：如果 doc/handoff.md 最後一次更新之後還有檔案被修改，或英文文件改了但中文版沒跟上，它會擋下 AI 一次，要求補上。

## 文件

每份文件都有兩個版本，內容相同：英文（`name.md`）和繁體中文（`name.zh-TW.md`）。先寫英文版，再寫中文版。這份檔案也一樣。

## Claude Code 會自動載入

@doc/project.md
@doc/handoff.md
