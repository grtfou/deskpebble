import { reportError } from "../shared/errors";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api } from "../shared/api";
import { installFrame } from "../shared/frame";
import { PLAIN_URL, findBareUrls, linkFromInput, parse, renderInto, safeHref, toMarkdown } from "../shared/markdown";

const win = getCurrentWebviewWindow();
const id = win.label.replace(/^note-/, "");
const panel = document.getElementById("panel")!;
const body = document.getElementById("body")!;
const warning = document.getElementById("warning")!;
const linkBox = document.getElementById("link-box") as HTMLFormElement;
const linkUrl = document.getElementById("link-url") as HTMLInputElement;

// ---- saving: 0.5 s after typing stops, on blur, before menus and on quit

/** What the app has stored; null after a failed save, so the next one tries
 *  again even if the note is empty by then. */
let saved: string | null = "";
let timer: number | undefined;

function save(): Promise<void> {
  window.clearTimeout(timer);
  timer = undefined;
  const md = toMarkdown(body);
  if (md === saved) return Promise.resolve();
  saved = md;
  return api.saveNoteContent(id, md).then(() => {
    warning.hidden = true;
  }).catch((err) => {
    saved = null;
    warning.textContent = String(err);
    warning.hidden = false;
    reportError(`cannot save the note: ${err}`);
  });
}

function scheduleSave(): void {
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void save(), 500);
}

// Notes have bold and links only: no italics or underline from the WebView's
// own shortcuts (Ctrl+I, Ctrl+U), which would be gone after a restart.
body.addEventListener("beforeinput", (e) => {
  if (e.inputType === "formatItalic" || e.inputType === "formatUnderline") e.preventDefault();
});

/** Set while a paste is being inserted: URLs inside it become links. */
let pasting = false;

body.addEventListener("input", (e) => {
  const ie = e as InputEvent;
  dropEmptyPlainMarks();
  // A typed URL becomes a link once something follows it (a space, a new
  // line), or when the note loses focus. A pasted one becomes a link at
  // once, even when it ends right at the caret.
  const ended = ie.inputType === "insertParagraph" || ie.inputType === "insertLineBreak" || /\s/.test(ie.data ?? "");
  if (!ie.isComposing && (pasting || ended)) linkify(!pasting);
  scheduleSave();
});
body.addEventListener("blur", () => {
  linkify(false);
  void save();
});
void listen("flush", () => save());

// ---- links

/** The link (inside the note) that contains `node`. */
function linkOf(node: Node | null): HTMLAnchorElement | null {
  const el = node instanceof Element ? node : node?.parentElement;
  const a = el?.closest("a");
  return a && body.contains(a) ? a : null;
}

/** The link the caret or selection is in. */
function selectedLink(): HTMLAnchorElement | null {
  const sel = getSelection();
  if (!sel || sel.rangeCount === 0) return null;
  return linkOf(sel.anchorNode) ?? linkOf(sel.focusNode);
}

/** The element that keeps the URL around `node` from becoming a link. */
function plainMarkOf(node: Node): Element | null {
  return node.parentElement?.closest(`[${PLAIN_URL}]`) ?? null;
}

/** A new line started at the end of a plain URL may copy the mark; without a
 *  URL in it, it must not apply to what is typed there next. */
function dropEmptyPlainMarks(): void {
  for (const mark of body.querySelectorAll(`[${PLAIN_URL}]`)) {
    if (findBareUrls(mark.textContent ?? "").length === 0) mark.removeAttribute(PLAIN_URL);
  }
}

/** Turns bare URLs in the text into links. `spareCaret`: leave alone a URL
 *  that ends at the caret, since it may still be being typed. */
function linkify(spareCaret: boolean): void {
  const sel = getSelection();
  const caret = sel && sel.rangeCount > 0 && sel.isCollapsed ? { node: sel.focusNode, offset: sel.focusOffset } : null;
  const texts: Text[] = [];
  const walker = document.createTreeWalker(body, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    if (!linkOf(n)) texts.push(n as Text);
  }
  /** Marks whose own URL (their first) has been passed. */
  const passed = new Set<Element>();
  for (const text of texts) {
    const hasCaret = caret?.node === text;
    let found = findBareUrls(text.data);
    const mark = plainMarkOf(text);
    if (mark && found.length > 0 && !passed.has(mark)) {
      passed.add(mark);
      found = found.slice(1);
    }
    const urls = found.filter((u) => !(spareCaret && hasCaret && caret!.offset === u.end));
    if (urls.length === 0) continue;
    // WebKit does not move the caret along when a text node is split, so
    // it is put back by hand: `at` is its offset in the original text.
    let at = hasCaret ? caret!.offset : -1;
    let place: (() => void) | null = null;
    // Last match first: splitting keeps the earlier offsets valid.
    for (const { start, end } of urls.reverse()) {
      const href = safeHref(text.data.slice(start, end));
      if (!href) continue;
      const rest = text.splitText(end);
      const url = text.splitText(start);
      const a = document.createElement("a");
      a.setAttribute("href", href);
      url.parentNode!.insertBefore(a, url);
      a.append(url);
      if (at > end) {
        const offset = at - end;
        place = () => sel!.collapse(rest, offset);
        at = -1;
      } else if (at >= start) {
        place = () => sel!.collapse(rest, 0); // in or right after the URL: after the link
        at = -1;
      }
    }
    if (at >= 0) {
      const offset = at;
      place = () => sel!.collapse(text, offset);
    }
    place?.();
  }
}

// Click a link: open it in the default browser. (To edit a link's text,
// move into it with the arrow keys.)
body.addEventListener("click", (e) => {
  const a = (e.target as Element).closest("a");
  if (!a) return;
  e.preventDefault();
  const href = safeHref(a.getAttribute("href"));
  if (href && !getSelection()?.toString()) void api.openLink(href);
});

// The link box (Cmd/Ctrl+K): sets the link of the selected text, edits the
// link the caret is in, or inserts a new link. Empty removes the link.
let boxRange: Range | null = null;
let boxLink: HTMLAnchorElement | null = null;

function openLinkBox(): void {
  const sel = getSelection();
  boxRange = sel && sel.rangeCount > 0 && body.contains(sel.anchorNode) ? sel.getRangeAt(0).cloneRange() : null;
  boxLink = selectedLink();
  linkUrl.value = boxLink?.getAttribute("href") ?? "";
  linkUrl.classList.remove("invalid");
  linkBox.hidden = false;
  linkUrl.focus();
  linkUrl.select();
}

/** Hides the box; `restore` puts the caret back where it was. */
function closeLinkBox(restore: boolean): void {
  if (linkBox.hidden) return;
  linkBox.hidden = true;
  if (restore) {
    body.focus();
    if (boxRange) {
      const sel = getSelection()!;
      sel.removeAllRanges();
      sel.addRange(boxRange);
    }
  }
}

linkBox.addEventListener("submit", (e) => {
  e.preventDefault();
  const typed = linkUrl.value.trim();
  const href = typed ? linkFromInput(typed) : null;
  if (typed && !href) {
    linkUrl.classList.add("invalid");
    return;
  }
  const link = boxLink;
  const range = boxRange;
  closeLinkBox(true);
  if (!href) {
    if (link) unlink();
  } else if (link) {
    link.setAttribute("href", href);
  } else if (range && !range.collapsed) {
    document.execCommand("createLink", false, href);
  } else {
    const shown = href.replace(/^mailto:/i, "");
    const html = `<a href="${escapeHtml(href)}">${escapeHtml(shown)}</a>`;
    document.execCommand("insertHTML", false, html);
  }
  scheduleSave();
});

document.getElementById("link-cancel")!.addEventListener("click", () => closeLinkBox(true));
linkUrl.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !e.isComposing) {
    e.preventDefault();
    closeLinkBox(true);
  }
});
// A click in the box outside the address field ("確定", "取消", the gaps)
// keeps the focus in the field. In WebKit a clicked button does not take the
// focus, so the focusout below would see no new target and close the box
// before the click arrives: "確定" did nothing.
linkBox.addEventListener("mousedown", (e) => {
  if (e.target !== linkUrl) e.preventDefault();
});
// Clicking back into the note closes the box without changes.
linkBox.addEventListener("focusout", (e) => {
  if (!linkBox.contains(e.relatedTarget as Node | null)) closeLinkBox(false);
});

/** Removes the link the caret is in, or every link in the selection. */
function unlink(): void {
  const sel = getSelection();
  if (!sel || sel.rangeCount === 0) return;
  const range = sel.getRangeAt(0);
  const here = selectedLink();
  const links = [...body.querySelectorAll("a")].filter((a) => a === here || (!sel.isCollapsed && range.intersectsNode(a)));
  let last: Node | null = null;
  for (const a of links) {
    const texts: Text[] = [];
    const walker = document.createTreeWalker(a, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) texts.push(n as Text);
    for (const text of texts) if (!plainMarkOf(text)) markPlainUrls(text);
    last = a.lastChild ?? last;
    a.replaceWith(...a.childNodes);
  }
  if (last) {
    const r = document.createRange();
    r.selectNodeContents(last);
    r.collapse(false);
    sel.removeAllRanges();
    sel.addRange(r);
  }
  scheduleSave();
}

/** Keeps the URLs in `text` from becoming links again by themselves. */
function markPlainUrls(text: Text): void {
  // Last match first: splitting keeps the earlier offsets valid.
  for (const { start, end } of findBareUrls(text.data).reverse()) {
    text.splitText(end);
    const url = text.splitText(start);
    const mark = document.createElement("span");
    mark.setAttribute(PLAIN_URL, "");
    url.replaceWith(mark);
    mark.append(url);
  }
}

function escapeHtml(s: string): string {
  return s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

// ---- shortcuts

// Cmd+B / Cmd+K on macOS, Ctrl+B / Ctrl+K on Windows. On macOS Ctrl+B and
// Ctrl+K stay the system's text keys (back one character, delete to the end
// of the line). Match the physical key (e.code) so they work whatever input
// method or layout is active.
const isMac = navigator.userAgent.includes("Mac");
body.addEventListener("keydown", (e) => {
  if (e.isComposing) return;
  const mod = isMac ? e.metaKey && !e.ctrlKey : e.ctrlKey && !e.metaKey;
  if (!mod || e.shiftKey || e.altKey) return;
  if (e.code === "KeyB" || e.key.toLowerCase() === "b") {
    e.preventDefault();
    document.execCommand("bold");
  } else if (e.code === "KeyK" || e.key.toLowerCase() === "k") {
    e.preventDefault();
    openLinkBox();
  }
});

// Paste as plain text, so pages and documents bring no fonts or colours.
body.addEventListener("paste", (e) => {
  const text = e.clipboardData?.getData("text/plain");
  if (text == null) return;
  e.preventDefault();
  pasting = true;
  try {
    document.execCommand("insertText", false, text);
  } finally {
    pasting = false;
  }
});

// ---- the right-click menu (native)

panel.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  closeLinkBox(false);
  // Right-click on a link: the menu acts on the whole link.
  const a = linkOf(e.target as Node);
  if (a) {
    const r = document.createRange();
    r.selectNodeContents(a);
    const sel = getSelection()!;
    sel.removeAllRanges();
    sel.addRange(r);
  }
  const inLink = a !== null || selectedLink() !== null;
  void save().then(() => api.showNoteMenu(id, inLink));
});

void win.listen<string>("note-command", async (e) => {
  await win.setFocus().catch(() => {});
  if (!body.contains(getSelection()?.anchorNode ?? null)) body.focus();
  if (e.payload === "bold") {
    document.execCommand("bold");
    scheduleSave();
  } else if (e.payload === "link") {
    openLinkBox();
  } else if (e.payload === "unlink") {
    unlink();
  }
});

// ---- paper and opacity

void win.listen<string>("note-color", (e) => {
  panel.dataset.color = e.payload;
});
void listen<number>("note-opacity", (e) => {
  panel.style.setProperty("--bg-alpha", String(e.payload));
});

/** Shows the note as it is stored, instead of what the page has. */
async function load(): Promise<void> {
  const note = await api.getNote(id);
  window.clearTimeout(timer);
  timer = undefined;
  panel.dataset.color = note.color;
  renderInto(body, parse(note.content), document);
  saved = toMarkdown(body);
}

// An import has changed this note.
void win.listen("note-replaced", () => {
  closeLinkBox(false);
  warning.hidden = true;
  void load();
});

async function start(): Promise<void> {
  const settings = await installFrame(panel);
  panel.style.setProperty("--bg-alpha", String(settings.noteOpacity));
  await load();
}

void start();
