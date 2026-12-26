import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { api, type PopupContent, type TooltipContent } from "../shared/api";
import { badge, findCategory } from "../shared/categories";
import { dayHeading, fromIso, spanText } from "../shared/dates";
import { COUNTRY_NAMES, holidayText } from "../shared/holidays";

const box = document.getElementById("box")!;
const date = document.getElementById("date")!;
const holidays = document.getElementById("holidays")!;
const list = document.getElementById("list")!;
const toast = document.getElementById("toast")!;
const toastText = document.getElementById("toast-text")!;

/** At most this many events; the rest are counted. */
const MAX_EVENTS = 6;

function showHover(content: TooltipContent): void {
  toast.hidden = true;
  toast.classList.remove("run");
  box.hidden = false;
  date.textContent = dayHeading(fromIso(content.date));
  holidays.replaceChildren(
    ...content.holidays.map((h) => {
      const row = document.createElement("div");
      row.className = `hol ${h.country}`;
      const country = document.createElement("span");
      country.className = "hol-country";
      country.textContent = COUNTRY_NAMES[h.country];
      const name = document.createElement("span");
      // Japanese shapes for characters both languages use.
      if (h.country === "japan") name.lang = "ja";
      name.textContent = holidayText(h);
      row.append(country, name);
      return row;
    }),
  );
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

/** The toast now showing; its fade's end is reported once. */
let toastSeq: number | undefined;

function showToast(seq: number, text: string): void {
  box.hidden = true;
  toast.hidden = false;
  toastText.textContent = text;
  // Start the fade again, also when a toast replaces one still showing.
  toast.classList.remove("run");
  void toast.offsetWidth;
  toast.classList.add("run");
  toastSeq = seq;
  const r = toast.getBoundingClientRect();
  void api.placeTooltip(seq, Math.ceil(r.width), Math.ceil(r.height));
}

toast.addEventListener("animationend", () => {
  if (toastSeq === undefined) return;
  void api.toastDone(toastSeq);
  toastSeq = undefined;
});

function show(content: PopupContent): void {
  if (content.kind === "toast") {
    showToast(content.seq, content.text);
  } else {
    toastSeq = undefined;
    showHover(content);
  }
}

// The script can run before the styles are there, and the popup is measured
// as soon as it has content: wait until everything has loaded.
const loaded = new Promise<void>((done) => {
  if (document.readyState === "complete") done();
  else window.addEventListener("load", () => done(), { once: true });
});

// Asks for the content only once it can hear about newer ones, so none that
// is sent in between is missed.
void loaded
  .then(() => listen<PopupContent>("popup-show", (e) => show(e.payload)))
  .then(() => api.tooltipReady())
  .then((content) => {
    if (content) show(content);
  });
