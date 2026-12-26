import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { api, type Holiday, type Occurrence } from "../shared/api";
import { badge, dayCategories } from "../shared/categories";
import { WEEKDAYS, byDay, isoDate, monthGrid, msToDayCheck, weekOfYear } from "../shared/dates";
import { installFrame } from "../shared/frame";
import { holidayMarks } from "../shared/holidays";

const panel = document.getElementById("panel")!;
const title = document.getElementById("title")!;
const grid = document.getElementById("grid") as HTMLTableElement;

/** First day of the month on view. */
let view = firstOfMonth(new Date());
/** Today, as YYYY-MM-DD; changes at midnight (see `checkDay`). */
let today = isoDate(new Date());
/** Events of the 42 days on view, by date; a multi-day event is on each of
 *  its days. */
let eventsByDate = new Map<string, Occurrence[]>();
/** Public holidays of the 42 days on view, by date. */
let holidaysByDate = new Map<string, Holiday[]>();

function firstOfMonth(d: Date): Date {
  return new Date(d.getFullYear(), d.getMonth(), 1);
}

function render(): void {
  const year = view.getFullYear();
  const month = view.getMonth();
  title.textContent = `${year} 年 ${month + 1} 月`;

  const head = `<tr><th class="wk"></th>${WEEKDAYS.map((d, i) => `<th class="${i === 0 ? "sun" : ""}">${d}</th>`).join("")}</tr>`;
  const cells = monthGrid(year, month, new Date());
  let rows = "";
  for (let r = 0; r < 6; r++) {
    rows += `<tr><td class="wk">${weekOfYear(cells[r * 7].date)}</td>`;
    for (let c = 0; c < 7; c++) {
      const cell = cells[r * 7 + c];
      const iso = isoDate(cell.date);
      const events = eventsByDate.get(iso);
      const categories = events ? dayCategories(events) : [];
      const holidays = holidaysByDate.get(iso);
      const holiday = holidayMarks(holidays ?? []);
      const cls = [
        c === 0 ? "sun" : "",
        cell.inMonth ? "" : "out",
        iso === today ? "today" : "",
        // Something for the popup to show.
        events || holidays ? "has-tip" : "",
        ...holiday.classes,
        // Events, none with a category: the plain dot.
        events && categories.length === 0 ? "dot" : "",
      ];
      // The first category's badge in the corner; "+" when there are more.
      const marks =
        holiday.html +
        (categories.length === 0
          ? ""
          : `<i class="cat">${badge(categories[0])}</i>` + (categories.length > 1 ? '<i class="more">+</i>' : ""));
      rows += `<td class="${cls.join(" ").trim()}" data-date="${iso}"><span>${cell.date.getDate()}</span>${marks}</td>`;
    }
    rows += "</tr>";
  }
  grid.innerHTML = head + rows;
}

/** Loads the events and holidays of the days on view, then redraws with
 *  their marks. */
let loading = 0;
async function loadDays(): Promise<void> {
  const cells = monthGrid(view.getFullYear(), view.getMonth(), new Date());
  const ticket = ++loading;
  const [from, to] = [isoDate(cells[0].date), isoDate(cells[41].date)];
  const [events, holidays] = await Promise.all([api.listEvents(from, to), api.listHolidays(from, to)]);
  if (ticket !== loading) return; // the month changed meanwhile
  eventsByDate = byDay(events, from, to);
  holidaysByDate = new Map();
  for (const h of holidays) holidaysByDate.set(h.date, [...(holidaysByDate.get(h.date) ?? []), h]);
  render();
}

function show(month: Date): void {
  hideTip();
  view = month;
  render();
  void loadDays();
}

document.getElementById("prev")!.addEventListener("click", () => {
  show(new Date(view.getFullYear(), view.getMonth() - 1, 1));
});
document.getElementById("next")!.addEventListener("click", () => {
  show(new Date(view.getFullYear(), view.getMonth() + 1, 1));
});
title.addEventListener("click", () => show(firstOfMonth(new Date())));

// ---- click a date: event editor

grid.addEventListener("click", (e) => {
  const cell = (e.target as Element).closest<HTMLElement>("td[data-date]");
  if (!cell) return;
  hideTip();
  void api.openEditor(cell.dataset.date!);
});

// ---- hover a date with events or a holiday for 0.3 s: popup

let hovered: HTMLElement | null = null;
let tipTimer: number | undefined;
let tipShown = false;

function hideTip(): void {
  window.clearTimeout(tipTimer);
  tipTimer = undefined;
  if (tipShown) {
    tipShown = false;
    void api.hideTooltip();
  }
}

grid.addEventListener("mouseover", (e) => {
  const cell = (e.target as Element).closest<HTMLElement>("td[data-date]");
  if (cell === hovered) return;
  hovered = cell;
  hideTip();
  if (!cell || !cell.classList.contains("has-tip")) return;
  tipTimer = window.setTimeout(() => {
    if (!cell.isConnected) return; // redrawn meanwhile; the next move starts over
    const r = cell.getBoundingClientRect();
    tipShown = true;
    void api.showTooltip(cell.dataset.date!, { x: r.left, y: r.top, width: r.width, height: r.height });
  }, 300);
});
grid.addEventListener("mouseleave", () => {
  hovered = null;
  hideTip();
});

// ---- right-click: the app's menu (the same as the tray's), instead of the
// WebView's own one

panel.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  // Forget the hovered date too, so the popup can come back once the menu
  // closes and the mouse moves.
  hovered = null;
  hideTip();
  void api.showCalendarMenu();
});

// ---- a new day: move the "today" mark (and the month, if it was on view)

function checkDay(): void {
  const now = isoDate(new Date());
  if (now === today) return;
  const wasOnTodaysMonth = today.slice(0, 7) === isoDate(view).slice(0, 7);
  today = now;
  if (wasOnTodaysMonth) show(firstOfMonth(new Date()));
  else render();
  void api.dayStarted();
}

function scheduleDayCheck(): void {
  window.setTimeout(() => {
    checkDay();
    scheduleDayCheck();
  }, msToDayCheck(new Date()));
}

panel.addEventListener("mouseenter", checkDay);
scheduleDayCheck();

// ---- updates from the app

void listen("events-changed", () => void loadDays());
void listen("holidays-changed", () => void loadDays());
void listen<number>("calendar-opacity", (e) => {
  panel.style.setProperty("--bg-alpha", String(e.payload));
});

render();
void loadDays();
void api.dayStarted();
void installFrame(panel).then((settings) => {
  panel.style.setProperty("--bg-alpha", String(settings.calendar.opacity));
});
