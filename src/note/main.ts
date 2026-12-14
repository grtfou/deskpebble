import "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api } from "../shared/api";
import { installFrame } from "../shared/frame";
import { parse, renderInto, toMarkdown } from "../shared/markdown";

const win = getCurrentWebviewWindow();
const id = win.label.replace(/^note-/, "");
const panel = document.getElementById("panel")!;
const body = document.getElementById("body")!;

// ---- saving: 0.5 s after typing stops, on blur, before menus and on quit

let saved = "";
let timer: number | undefined;

function save(): Promise<void> {
  window.clearTimeout(timer);
  timer = undefined;
  const md = toMarkdown(body);
  if (md === saved) return Promise.resolve();
  saved = md;
  return api.saveNoteContent(id, md).catch((err) => {
    saved = ""; // try again next time
    console.error("DeskPebble: save failed", err);
  });
}

body.addEventListener("input", () => {
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void save(), 500);
});
body.addEventListener("blur", () => void save());
void listen("flush", () => save());

// ---- editing

// Cmd+B on macOS, Ctrl+B on Windows. Match the physical key (e.code) so the
// shortcut works whatever input method or keyboard layout is active.
body.addEventListener("keydown", (e) => {
  if (e.isComposing) return;
  const mod = e.metaKey || e.ctrlKey;
  const isB = e.code === "KeyB" || e.key.toLowerCase() === "b";
  if (mod && !e.shiftKey && !e.altKey && isB) {
    e.preventDefault();
    document.execCommand("bold");
  }
});

// Paste as plain text, so pages and documents bring no fonts or colours.
body.addEventListener("paste", (e) => {
  const text = e.clipboardData?.getData("text/plain");
  if (text == null) return;
  e.preventDefault();
  document.execCommand("insertText", false, text);
});

// Never let a link navigate the note window itself. Phase 3 opens links in
// the default browser instead.
body.addEventListener("click", (e) => {
  if ((e.target as Element).closest("a")) e.preventDefault();
});

// Right-click: the native note menu (new note, delete note).
panel.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  void save().then(() => api.showNoteMenu(id));
});

void win.listen<string>("note-color", (e) => {
  panel.dataset.color = e.payload;
});

async function start(): Promise<void> {
  const settings = await installFrame(panel);
  panel.style.setProperty("--bg-alpha", String(settings.noteOpacity));
  const note = await api.getNote(id);
  panel.dataset.color = note.color;
  renderInto(body, parse(note.content), document);
  saved = toMarkdown(body);
}

void start();
