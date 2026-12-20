import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { api, type TooltipContent } from "../shared/api";
import { badge, findCategory } from "../shared/categories";
import { dayHeading, fromIso, spanText } from "../shared/dates";

const box = document.getElementById("box")!;
const date = document.getElementById("date")!;
const list = document.getElementById("list")!;

/** At most this many events; the rest are counted. */
const MAX_EVENTS = 6;

function show(content: TooltipContent): void {
  date.textContent = dayHeading(fromIso(content.date));
  const shown = content.events.slice(0, MAX_EVENTS);
  // With any badge, every row keeps room for one, so the titles line up.
  box.classList.toggle("badges", shown.some((e) => findCategory(e.category)));
  const rows = shown.map((e) => {
    const row = document.createElement("div");
    row.className = "ev";
    const category = findCategory(e.category);
    if (category) row.innerHTML = badge(category, "ev-badge");
    const title = document.createElement("div");
    title.className = "ev-title";
    if (e.time) {
      const time = document.createElement("span");
      time.className = "ev-time";
      time.textContent = e.time;
      title.append(time);
    }
    title.append(e.title);
    row.append(title);
    const span = spanText(e);
    if (span) {
      const line = document.createElement("div");
      line.className = "ev-span";
      line.textContent = span;
      row.append(line);
    }
    if (e.note) {
      const note = document.createElement("div");
      note.className = "ev-note";
      note.textContent = e.note;
      row.append(note);
    }
    return row;
  });
  const hidden = content.events.length - MAX_EVENTS;
  if (hidden > 0) {
    const more = document.createElement("div");
    more.className = "more";
    more.textContent = `還有 ${hidden} 項…`;
    rows.push(more);
  }
  list.replaceChildren(...rows);
  // Measured right away: a hidden window gets no animation frames.
  const r = box.getBoundingClientRect();
  void api.placeTooltip(content.seq, Math.ceil(r.width), Math.ceil(r.height));
}

void listen<TooltipContent>("tooltip-show", (e) => show(e.payload));
void api.tooltipReady().then((content) => {
  if (content) show(content);
});
