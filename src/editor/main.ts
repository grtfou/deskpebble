import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type EventItem } from "../shared/api";
import { CATEGORIES, badge, findCategory } from "../shared/categories";
import { dayHeading, fromIso, isoDate } from "../shared/dates";

declare global {
  interface Window {
    /** Set by the app when it opens this window (`popups::open_editor`). */
    __EDITOR_DATE__?: string;
  }
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const heading = $("heading");
const list = $<HTMLUListElement>("list");
const empty = $("empty");
const formTitle = $("form-title");
const titleInput = $<HTMLInputElement>("title");
const timeInput = $<HTMLInputElement>("time");
const noteInput = $<HTMLTextAreaElement>("note");
const categoryBox = $("categories");
const errorBox = $("error");
const deleteButton = $<HTMLButtonElement>("delete");

let date = window.__EDITOR_DATE__ ?? isoDate(new Date());
let events: EventItem[] = [];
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

async function load(day: string, keepForm = false): Promise<void> {
  if (day !== date) keepForm = false;
  date = day;
  heading.textContent = dayHeading(fromIso(day));
  events = await api.listEvents(day, day);
  if (!keepForm || (editing && !events.some((e) => e.id === editing))) startNew();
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
      li.addEventListener("click", () => edit(e));
      return li;
    }),
  );
  empty.hidden = events.length > 0;
}

function edit(e: EventItem): void {
  editing = e.id;
  titleInput.value = e.title;
  timeInput.value = e.time ?? "";
  noteInput.value = e.note ?? "";
  setCategory(e.category);
  formTitle.textContent = "修改事件";
  deleteButton.hidden = false;
  disarmDelete();
  errorBox.textContent = "";
  renderList();
  titleInput.focus();
}

function startNew(): void {
  editing = null;
  titleInput.value = "";
  timeInput.value = "";
  noteInput.value = "";
  setCategory(null);
  formTitle.textContent = "新增事件";
  deleteButton.hidden = true;
  disarmDelete();
  errorBox.textContent = "";
  renderList();
  titleInput.focus();
}

async function save(): Promise<void> {
  errorBox.textContent = "";
  try {
    await api.saveEvent({
      id: editing,
      date,
      time: timeInput.value || null,
      title: titleInput.value,
      note: noteInput.value || null,
      category: chosenCategory(),
    });
    await load(date);
  } catch (err) {
    errorBox.textContent = String(err);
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
  if (!editing) return;
  if (deleteArmed === undefined) {
    deleteButton.textContent = "確定刪除？";
    deleteArmed = window.setTimeout(disarmDelete, 3000);
    return;
  }
  disarmDelete();
  await api.deleteEvent(editing);
  await load(date);
});

const close = () => void getCurrentWindow().close();

$("new").addEventListener("click", startNew);
$("save").addEventListener("click", () => void save());
$("close").addEventListener("click", close);

/** Enter that only confirms input-method text (Safari sends keyCode 229). */
const composing = (e: KeyboardEvent) => e.isComposing || e.keyCode === 229;

// Enter saves (in the note it is a line break); Esc closes.
for (const input of [titleInput, timeInput]) {
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !composing(e)) {
      e.preventDefault();
      void save();
    }
  });
}
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !composing(e)) close();
});

void listen<string>("editor-date", (e) => void load(e.payload));
void listen("events-changed", () => void load(date, true));

void load(date);
