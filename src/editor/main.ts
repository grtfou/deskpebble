import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type EditorTarget, type Occurrence } from "../shared/api";
import { CATEGORIES, badge, findCategory } from "../shared/categories";
import { addDays, dayHeading, fromIso, isoDate, monthlyRange, shortRange, spanText } from "../shared/dates";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const heading = $("heading");
const list = $<HTMLUListElement>("list");
const empty = $("empty");
const formTitle = $("form-title");
const titleInput = $<HTMLInputElement>("title");
const startInput = $<HTMLInputElement>("start");
const multiBox = $<HTMLInputElement>("multi");
const endRow = $("end-row");
const endInput = $<HTMLInputElement>("end");
const repeatBox = $<HTMLInputElement>("repeat");
const repeatRow = $("repeat-row");
const monthlyChoice = $<HTMLInputElement>("monthly");
const yearlyChoice = $<HTMLInputElement>("yearly");
const timeInput = $<HTMLInputElement>("time");
const noteInput = $<HTMLTextAreaElement>("note");
const categoryBox = $("categories");
const wholeHint = $("whole");
const errorBox = $("error");
const deleteButton = $<HTMLButtonElement>("delete");
const buttons = $("buttons");
const unsavedBar = $("unsaved");

/** The day whose events are listed. */
let date = isoDate(new Date());
let events: Occurrence[] = [];
/** Id of the event in the form, or null for a new one. */
let editing: string | null = null;

// ---- category: "無" (none) and one choice per category, as radio buttons

/** A dashed ring: no category. */
const NO_CATEGORY_ICON =
  '<svg class="badge" viewBox="0 0 24 24" aria-hidden="true" focusable="false">' +
  '<circle cx="12" cy="12" r="10.5" fill="none" stroke="#aaa" stroke-width="1.6" stroke-dasharray="3.3 2.6"/></svg>';

const choices = [{ id: "", name: "無", icon: NO_CATEGORY_ICON }].concat(
  CATEGORIES.map((c) => ({ id: c.id, name: c.name, icon: badge(c) })),
);
const categoryInputs = choices.map(({ id, name, icon }) => {
  const label = document.createElement("label");
  label.className = "chip";
  label.title = name;
  const input = document.createElement("input");
  input.type = "radio";
  input.name = "category";
  input.value = id;
  input.addEventListener("change", showCategory);
  const text = document.createElement("span");
  text.textContent = name;
  label.append(input);
  label.insertAdjacentHTML("beforeend", icon);
  label.append(text);
  categoryBox.append(label);
  return input;
});

/** Checks the choice for `id`; an unknown id shows as none. */
function setCategory(id: string | null): void {
  const known = findCategory(id) ? id : "";
  for (const input of categoryInputs) input.checked = input.value === known;
  showCategory();
}

function showCategory(): void {
  for (const input of categoryInputs) input.parentElement!.classList.toggle("selected", input.checked);
}

function chosenCategory(): string | null {
  return categoryInputs.find((i) => i.checked)?.value || null;
}

// ---- multi-day: the end date shows only while the box is ticked

function setEnd(end: string | null): void {
  multiBox.checked = end !== null;
  endInput.value = end ?? "";
  showEnd();
}

function showEnd(): void {
  endRow.hidden = !multiBox.checked;
  // The picker then offers no day before the start.
  endInput.min = startInput.value;
}

multiBox.addEventListener("change", () => {
  // A first guess: the day after the start.
  if (multiBox.checked && !endInput.value && startInput.value) endInput.value = addDays(startInput.value, 1);
  showEnd();
  if (multiBox.checked) endInput.focus();
});
startInput.addEventListener("change", showEnd);

// ---- repeating: every month or every year, only while the box is ticked

function setRepeat(repeat: string | null): void {
  monthlyChoice.checked = repeat === "monthly";
  // Also the first choice when the box is ticked.
  yearlyChoice.checked = !monthlyChoice.checked;
  repeatBox.checked = repeat === "monthly" || repeat === "yearly";
  repeatRow.hidden = !repeatBox.checked;
}

function chosenRepeat(): string | null {
  if (!repeatBox.checked) return null;
  return monthlyChoice.checked ? "monthly" : "yearly";
}

repeatBox.addEventListener("change", () => {
  repeatRow.hidden = !repeatBox.checked;
});

// ---- text not yet saved: leaving the form asks first

/** The form as it was filled; it has changed when it looks different. */
let filled = formState();
/** What waits for the answer: closing, another day or another event. */
let waiting: (() => void) | null = null;

function formState(): string {
  const end = multiBox.checked ? endInput.value : null;
  return JSON.stringify([
    titleInput.value,
    startInput.value,
    end,
    chosenRepeat(),
    timeInput.value,
    noteInput.value,
    chosenCategory(),
  ]);
}

/** Set while a save or delete runs: a double click or a held Enter must not
 *  add the same event twice. */
let busy = false;
/** Asked for meanwhile, such as closing: done once that has finished. */
let next: (() => void) | null = null;

function notBusy(): void {
  busy = false;
  const go = next;
  next = null;
  if (go) leaveForm(go);
}

/** Does `go`, which drops the form; asks first when it has changed. */
function leaveForm(go: () => void): void {
  if (busy) {
    next = go;
    return;
  }
  if (formState() === filled) {
    go();
    return;
  }
  waiting = go;
  buttons.hidden = true;
  unsavedBar.hidden = false;
  $("unsaved-save").focus();
}

function hideUnsaved(): void {
  waiting = null;
  unsavedBar.hidden = true;
  buttons.hidden = false;
}

function keepEditing(): void {
  hideUnsaved();
  titleInput.focus();
}

// A double click on "關閉" (Close) must not answer the question as well: its
// second click lands on this bar.
unsavedBar.addEventListener("click", (e) => e.detail > 1 && e.stopPropagation(), true);
$("unsaved-stay").addEventListener("click", keepEditing);
$("unsaved-discard").addEventListener("click", () => {
  const go = waiting;
  hideUnsaved();
  go?.();
});
$("unsaved-save").addEventListener("click", () => {
  const go = waiting;
  hideUnsaved();
  if (go) void save(go);
});

/** Counts the loads: an answer that comes after a newer load is dropped. */
let loading = 0;

/** Lists the events of `day`, with event `id` in the form, or a new one. */
async function load(day: string, id: string | null = null): Promise<void> {
  const ticket = ++loading;
  date = day;
  heading.textContent = dayHeading(fromIso(day));
  void api.editorShows(day);
  const found = await api.listEvents(day, day);
  if (ticket !== loading) return;
  events = found;
  const chosen = events.find((e) => e.id === id);
  if (chosen) edit(chosen);
  else startNew();
}

/** The data changed (here or in another window): lists the day again and
 *  keeps the form, unless its event is gone from this day. */
async function refresh(): Promise<void> {
  const ticket = loading;
  const found = await api.listEvents(date, date);
  if (ticket !== loading) return; // that load brings the new data itself
  events = found;
  if (editing && !events.some((e) => e.id === editing)) startNew();
  else renderList();
}

function renderList(): void {
  list.replaceChildren(
    ...events.map((e) => {
      const li = document.createElement("li");
      li.className = e.id === editing ? "selected" : "";
      const mark = document.createElement("span");
      mark.className = "mark";
      const category = findCategory(e.category);
      if (category) mark.innerHTML = badge(category);
      const when = document.createElement("span");
      when.className = "when";
      when.textContent = e.time ?? "整天";
      const what = document.createElement("span");
      what.className = "what";
      what.textContent = e.title;
      li.append(mark, when, what);
      const spanLabel = spanText(e);
      if (spanLabel) {
        const span = document.createElement("span");
        span.className = "span";
        span.textContent = spanLabel;
        li.append(span);
      }
      li.addEventListener("click", () => {
        if (e.id !== editing) leaveForm(() => edit(e));
      });
      return li;
    }),
  );
  empty.hidden = events.length > 0;
}

function edit(e: Occurrence): void {
  editing = e.id;
  titleInput.value = e.title;
  // The stored dates, not this showing's: the day clicked may be in the
  // middle of the event, or in a later year.
  startInput.value = e.date;
  setEnd(e.endDate);
  setRepeat(e.repeat);
  wholeHint.textContent = wholeText(e);
  wholeHint.hidden = !wholeHint.textContent;
  timeInput.value = e.time ?? "";
  noteInput.value = e.note ?? "";
  setCategory(e.category);
  formTitle.textContent = "修改事件";
  deleteButton.hidden = false;
  disarmDelete();
  formFilled();
}

/** The form holds an event as stored, or nothing: nothing to save yet. */
function formFilled(): void {
  errorBox.textContent = "";
  filled = formState();
  hideUnsaved();
  renderList();
  titleInput.focus();
}

/** What saving and deleting affect, for an event of more than one day. */
function wholeText(e: Occurrence): string {
  if (e.repeat === "monthly") {
    return `儲存和刪除會套用到每一個月${e.endDate ? `的 ${monthlyRange(e.date, e.endDate)}` : ""}。`;
  }
  const days = e.endDate ? shortRange(e.date, e.endDate) : "";
  if (e.repeat === "yearly") return `儲存和刪除會套用到每一年${days ? `的 ${days}` : ""}。`;
  return days ? `儲存和刪除會套用到整段 ${days}。` : "";
}

function startNew(): void {
  editing = null;
  titleInput.value = "";
  startInput.value = date;
  setEnd(null);
  setRepeat(null);
  wholeHint.hidden = true;
  timeInput.value = "";
  noteInput.value = "";
  setCategory(null);
  formTitle.textContent = "新增事件";
  deleteButton.hidden = true;
  disarmDelete();
  formFilled();
}

/** Saves the form, then does `go`; without it, lists the day again. */
async function save(go?: () => void): Promise<void> {
  if (busy) return;
  errorBox.textContent = "";
  // An incomplete date has no value.
  if (!startInput.value) {
    errorBox.textContent = "請選擇開始日";
    return;
  }
  if (multiBox.checked && !endInput.value) {
    errorBox.textContent = "請選擇結束日";
    return;
  }
  busy = true;
  try {
    const saved = await api.saveEvent({
      id: editing,
      date: startInput.value,
      endDate: multiBox.checked ? endInput.value : null,
      repeat: chosenRepeat(),
      time: timeInput.value || null,
      title: titleInput.value,
      note: noteInput.value || null,
      category: chosenCategory(),
    });
    const leave = next ?? go;
    next = null;
    if (leave) {
      leave();
      return;
    }
    await load(date);
    // Moved to other days: show it there (this also renames the window).
    if (!next && !events.some((e) => e.id === saved.id)) await api.openEditor(saved.date);
  } catch (err) {
    errorBox.textContent = String(err);
  } finally {
    notBusy();
  }
}

// Delete takes two clicks: the first one asks, for 3 seconds.
let deleteArmed: number | undefined;
function disarmDelete(): void {
  window.clearTimeout(deleteArmed);
  deleteArmed = undefined;
  deleteButton.textContent = "刪除";
}
deleteButton.addEventListener("click", async () => {
  if (!editing || busy) return;
  if (deleteArmed === undefined) {
    deleteButton.textContent = "確定刪除？";
    deleteArmed = window.setTimeout(disarmDelete, 3000);
    return;
  }
  disarmDelete();
  busy = true;
  try {
    await api.deleteEvent(editing);
    await load(date);
  } catch (err) {
    errorBox.textContent = String(err);
  } finally {
    notBusy();
  }
});

const editorWindow = getCurrentWindow();
/** Closes without asking again. */
const closeNow = () => void editorWindow.destroy();
const close = () => leaveForm(closeNow);

// The window's own close button, and Cmd+W on macOS.
void editorWindow.onCloseRequested((e) => {
  e.preventDefault();
  close();
});

$("new").addEventListener("click", () => leaveForm(startNew));
// The second click of a double click would only complain about the form the
// first one has just emptied.
$("save").addEventListener("click", (e) => {
  if (e.detail < 2) void save();
});
$("close").addEventListener("click", close);

/** Enter that only confirms input-method text (Safari sends keyCode 229). */
const composing = (e: KeyboardEvent) => e.isComposing || e.keyCode === 229;

// Enter saves (in the note it is a line break); Esc closes.
for (const input of [titleInput, startInput, endInput, timeInput]) {
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !composing(e)) {
      e.preventDefault();
      if (!e.repeat) void save();
    }
  });
}
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || composing(e)) return;
  if (waiting) {
    keepEditing();
    return;
  }
  // In a date field, Esc only leaves the field (and its picker).
  const field = [startInput, endInput].find((input) => input === document.activeElement);
  if (field) field.blur();
  else close();
});

void listen("events-changed", () => void refresh());

// Asks what to show only once it can hear about a newer choice, so a date
// clicked while this page was loading is not missed.
void listen<EditorTarget>("editor-open", ({ payload: { date: day, id } }) => {
  // Already in the form: only brought forward, with what was typed.
  const same = day === date && (id === null || id === editing);
  if (same && formState() !== filled) return;
  leaveForm(() => void load(day, id));
})
  .then(() => api.editorTarget())
  .then((target) => {
    if (loading === 0) void load(target?.date ?? date, target?.id);
  });
