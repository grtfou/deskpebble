import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type EventItem } from "../shared/api";
import { fullRange, monthlyRange, shortRange } from "../shared/dates";

const monthly = document.getElementById("monthly")!;
const yearly = document.getElementById("yearly")!;
const others = document.getElementById("others")!;
const empty = document.getElementById("empty")!;
const problem = document.getElementById("problem")!;

const TRASH =
  '<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor"' +
  ' stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">' +
  '<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l.8 12.5h9.4L17.5 7M10.3 10.5v5.5M13.7 10.5v5.5"/></svg>';

// Delete takes two clicks, as in the event editor: the first one asks, for
// 3 seconds. Only one event asks at a time.
let armed: { button: HTMLButtonElement; timer: number } | undefined;

function disarm(): void {
  if (!armed) return;
  window.clearTimeout(armed.timer);
  armed.button.classList.remove("armed");
  armed.button.innerHTML = TRASH;
  armed = undefined;
}

function clickTrash(button: HTMLButtonElement, e: EventItem): void {
  problem.hidden = true;
  if (armed?.button === button) {
    disarm();
    // The list redraws on "events-changed"; if it fails, the event stays.
    api.deleteEvent(e.id).catch((err: unknown) => {
      problem.textContent = `沒有刪除「${e.title}」：${String(err)}`;
      problem.hidden = false;
    });
    return;
  }
  disarm();
  button.classList.add("armed");
  button.textContent = "確定刪除？";
  armed = { button, timer: window.setTimeout(disarm, 3000) };
}

/** An event that repeats has no year (or month) of its own. */
function dateText(e: EventItem): string {
  if (e.repeat === "monthly") return monthlyRange(e.date, e.endDate);
  return e.repeat === "yearly" ? shortRange(e.date, e.endDate) : fullRange(e.date, e.endDate);
}

function row(e: EventItem): HTMLLIElement {
  const li = document.createElement("li");
  const open = document.createElement("button");
  open.type = "button";
  open.className = "open";
  const when = document.createElement("span");
  when.className = "when";
  when.textContent = dateText(e);
  const what = document.createElement("span");
  what.className = "what";
  what.textContent = e.title;
  open.append(when, what);
  open.title = e.title;
  open.addEventListener("click", () => void api.openEditor(e.date, e.id));

  const trash = document.createElement("button");
  trash.type = "button";
  trash.className = "trash";
  trash.title = "刪除";
  trash.setAttribute("aria-label", `刪除 ${e.title}`);
  trash.innerHTML = TRASH;
  trash.addEventListener("click", () => clickTrash(trash, e));
  li.append(open, trash);
  return li;
}

function fill(section: HTMLElement, events: EventItem[]): void {
  section.querySelector("ul")!.replaceChildren(...events.map(row));
  // As wide as the longest date, so the titles of a section line up.
  section.style.setProperty("--when", `${Math.max(...events.map((e) => dateText(e).length), 0)}ch`);
  section.hidden = events.length === 0;
}

let loading = 0;
async function load(): Promise<void> {
  const ticket = ++loading;
  const events = await api.listAllEvents(); // already in order
  if (ticket !== loading) return;
  disarm();
  problem.hidden = true;
  const scroll = document.body.scrollTop;
  fill(monthly, events.filter((e) => e.repeat === "monthly"));
  fill(yearly, events.filter((e) => e.repeat === "yearly"));
  fill(others, events.filter((e) => e.repeat !== "monthly" && e.repeat !== "yearly"));
  empty.hidden = events.length > 0;
  document.body.scrollTop = scroll;
}

document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") void getCurrentWindow().close();
});

void listen("events-changed", () => void load());
void load();
