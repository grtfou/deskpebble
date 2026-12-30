import { test } from "node:test";
import assert from "node:assert/strict";
import { mergeText, passwordProblem } from "../src/transfer/texts.ts";

test("a password for an export: 12 characters, typed twice alike", () => {
  const ok = "十二個字的密碼剛剛好對吧";
  assert.equal([...ok].length, 12);
  assert.equal(passwordProblem(ok, ok), "");
  assert.match(passwordProblem(ok.slice(1), ok.slice(1)), /至少要 12 個字/);
  assert.match(passwordProblem("🔑".repeat(11), "🔑".repeat(11)), /至少要 12 個字/);
  assert.match(passwordProblem(ok, ok + "a"), /不一樣/);
  // The same letters, typed as one character or as a letter and its accent.
  assert.equal(passwordProblem("caf\u00e9 caf\u00e9 123", "cafe\u0301 cafe\u0301 123"), "");
  assert.match(passwordProblem("e\u0301".repeat(6), "e\u0301".repeat(6)), /至少要 12 個字/);
});

test("what a merge would do", () => {
  const none = { addedEvents: 0, updatedEvents: 0, addedNotes: 0, updatedNotes: 0 };
  assert.deepEqual(mergeText(none), { text: "這台電腦已經有檔案裡的所有資料。", possible: false });
  assert.equal(mergeText(null).possible, false);
  assert.equal(
    mergeText({ addedEvents: 12, updatedEvents: 2, addedNotes: 3, updatedNotes: 1 }).text,
    "新增 12 個事件、3 張便條，更新 2 個事件、1 張便條。每張新便條會在桌面上開一個視窗。這裡的其他資料和設定不變。",
  );
  assert.equal(mergeText({ ...none, updatedNotes: 1 }).text, "更新 1 張便條。這裡的其他資料和設定不變。");
});
