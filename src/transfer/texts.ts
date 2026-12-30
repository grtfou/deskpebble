import type { MergeChanges } from "../shared/api";

/** Also checked in `transfer/mod.rs`. */
export const MIN_PASSWORD = 12;

/** Why this password can't be used for an export, or "". */
export function passwordProblem(typed: string, again: string): string {
  // As `api.ts` sends it; a character is a code point, as in Rust.
  if ([...typed.normalize("NFC")].length < MIN_PASSWORD) return `密碼至少要 ${MIN_PASSWORD} 個字。`;
  return typed.normalize("NFC") === again.normalize("NFC") ? "" : "兩次輸入的密碼不一樣。";
}

/** What merging would do, and whether there is anything to merge. */
export function mergeText(changes: MergeChanges | null): { text: string; possible: boolean } {
  if (!changes) return { text: "合併後會超過 10,000 個事件或 1,000 張便條，所以不能合併。", possible: false };
  const list = (events: number, notes: number) =>
    [events && `${events} 個事件`, notes && `${notes} 張便條`].filter(Boolean).join("、");
  const added = list(changes.addedEvents, changes.addedNotes);
  const updated = list(changes.updatedEvents, changes.updatedNotes);
  if (!added && !updated) return { text: "這台電腦已經有檔案裡的所有資料。", possible: false };
  const parts = [added && `新增 ${added}`, updated && `更新 ${updated}`].filter(Boolean);
  const windows = changes.addedNotes > 0 ? "每張新便條會在桌面上開一個視窗。" : "";
  return { text: `${parts.join("，")}。${windows}這裡的其他資料和設定不變。`, possible: true };
}
