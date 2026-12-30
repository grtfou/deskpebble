/**
 * Note text format: a small Markdown subset (implementation plan §3.6).
 *
 *   **bold**          [text](https://…)     bare https://… links
 *   line breaks       escapes: \*  \[  \]  \\
 *   https\://…        a URL that is not a link ("Remove link")
 *   "- [ ] ", "- [x] ", "- " and "\- " at the start of a line: list marks,
 *                     shown as they are
 *
 * Both directions go through `Line[]` (each line a list of styled
 * segments), so the different HTML that WebKit and Chromium produce while
 * editing ends up as the same text.
 */

export interface Segment {
  text: string;
  bold: boolean;
  href: string | null;
  /** The first URL in `text` stays plain text, not a link. */
  plain?: true;
}
/** Marks the element around such a URL in the editor. */
export const PLAIN_URL = "data-plain-url";
export type Line = Segment[];

/** Only http, https and mailto links are kept. */
export function safeHref(url: string | null | undefined): string | null {
  const u = url?.trim();
  return u && /^(https?:\/\/\S|mailto:\S)/i.test(u) && !/\s/.test(u) ? u : null;
}

// A bare URL runs over printable ASCII; CJK text or full-width punctuation
// right after it ends it. Trailing sentence punctuation is not part of it,
// except a ")" that closes a "(" of the URL: ".../Mercury_(planet)".
const BARE_URL = /https?:\/\/[^\s<>"[\]\u0080-\uffff]+/g;
/** Text that ends inside a URL, or just after "https://": what is added to it
 *  belongs to the URL. */
const OPEN_URL = new RegExp(BARE_URL.source.replace(/\+$/, "*$"));

function trimUrl(url: string): string {
  const count = (c: string) => url.split(c).length - 1;
  while (/[.,;:!?'")\]}]$/.test(url) && !(url.endsWith(")") && count("(") >= count(")"))) url = url.slice(0, -1);
  return url;
}

const ESCAPABLE = "\\*[]";
const escapeText = (s: string) => s.replace(/[\\*[\]]/g, "\\$&");

// ---------------------------------------------------------------- Markdown → lines

export function parse(md: string): Line[] {
  return md.replace(/\r\n?/g, "\n").split("\n").map(parseLine);
}

function parseLine(src: string): Line {
  const out: Line = [];
  let bold = false;
  let buf = "";
  /** Where in `buf` the escaped colons of plain URLs are. */
  let colons: number[] = [];
  const flush = () => {
    if (buf) pushText(out, buf, bold, colons);
    buf = "";
    colons = [];
  };
  for (let i = 0; i < src.length; ) {
    const c = src[i];
    if (c === "\\" && i + 1 < src.length && ESCAPABLE.includes(src[i + 1])) {
      buf += src[i + 1];
      i += 2;
    } else if (src.startsWith("\\://", i)) {
      colons.push(buf.length);
      buf += ":";
      i += 2;
    } else if (c === "*" && src[i + 1] === "*") {
      flush();
      bold = !bold;
      i += 2;
    } else if (c === "[" && matchLink(src, i)) {
      const link = matchLink(src, i)!;
      flush();
      out.push({ text: link.text, bold, href: link.href });
      i = link.end;
    } else {
      buf += c;
      i++;
    }
  }
  flush();
  return merge(out);
}

/** `[text](url)` starting at `start`, with a safe url and non-empty text. */
function matchLink(src: string, start: number): { text: string; href: string; end: number } | null {
  let text = "";
  let i = start + 1;
  for (; i < src.length && src[i] !== "]"; i++) {
    if (src[i] === "\\" && i + 1 < src.length && ESCAPABLE.includes(src[i + 1])) {
      text += src[++i];
    } else if (src[i] === "[") {
      return null;
    } else {
      text += src[i];
    }
  }
  if (src[i] !== "]" || src[i + 1] !== "(") return null;
  const close = src.indexOf(")", i + 2);
  const href = close < 0 ? null : safeHref(src.slice(i + 2, close));
  return href && text ? { text, href, end: close + 1 } : null;
}

/** Where bare `http(s)://` URLs are in plain text (end is exclusive). */
export function findBareUrls(text: string): { start: number; end: number }[] {
  const found: { start: number; end: number }[] = [];
  for (const m of text.matchAll(BARE_URL)) {
    const url = trimUrl(m[0]);
    if (safeHref(url)) found.push({ start: m.index!, end: m.index! + url.length });
  }
  return found;
}

/** What the user typed in the link box as a link, or null: a scheme is
 *  added when missing ("example.com" → "https://example.com"). */
export function linkFromInput(input: string): string | null {
  const s = input.trim();
  if (!s) return null;
  if (/^(https?|mailto):/i.test(s)) return safeHref(s);
  // Other schemes are refused; "localhost:3000" is a host, not a scheme.
  if (/^[a-z][a-z0-9+.-]*:(\/\/|[^\d])/i.test(s)) return null;
  if (/^[^\s@/]+@[^\s@/]+\.[^\s@/]+$/.test(s)) return safeHref(`mailto:${s}`);
  return safeHref(`https://${s}`);
}

/** Plain text, with bare URLs turned into links, except those whose colon
 *  is at one of `colons`. */
function pushText(out: Line, text: string, bold: boolean, colons: number[]): void {
  let last = 0;
  for (const { start, end } of findBareUrls(text)) {
    if (start > last) out.push({ text: text.slice(last, start), bold, href: null });
    const url = text.slice(start, end);
    if (colons.includes(start + url.indexOf(":"))) out.push({ text: url, bold, href: null, plain: true });
    else out.push({ text: url, bold, href: url });
    last = end;
  }
  if (last < text.length) out.push({ text: text.slice(last), bold, href: null });
}

// ---------------------------------------------------------------- lines → Markdown

/** Marks at the start of a line: an open and a done checklist item, a plain
 *  list item, and "- " that is no list item. The editor shows them as text,
 *  and they are saved as they are: never escaped, never bold. */
const LIST_MARK = /^(?:- \[[ x]\] |- |\\- )/;

/** The mark a line begins with ("" for none), and the line without it. */
function splitMark(line: Line): [string, Line] {
  const mark = LIST_MARK.exec(line.map((s) => s.text).join(""))?.[0] ?? "";
  const rest: Line = [];
  let left = mark.length;
  for (const seg of line) {
    // Text of a link is not a mark.
    if (left > 0 && seg.href) return ["", line];
    rest.push({ ...seg, text: seg.text.slice(left) });
    left -= Math.min(left, seg.text.length);
  }
  return [mark, rest];
}

export function serialize(lines: Line[]): string {
  return lines.map(serializeLine).join("\n");
}

function serializeLine(line: Line): string {
  const [mark, rest] = splitMark(line);
  const segs = merge(rest);
  let out = mark;
  let bold = false;
  /** The text since the last link or change of bold. */
  let run = "";
  segs.forEach((seg, i) => {
    // One ** pair around each bold run, not around each piece.
    if (seg.bold !== bold) {
      out += "**";
      bold = seg.bold;
      run = "";
    }
    // What follows in the output: a change of bold starts with "**".
    const change = segs.findIndex((s, k) => k > i && s.bold !== seg.bold);
    const following = segs.slice(i + 1, change < 0 ? undefined : change).map((s) => s.href ?? s.text).join("");
    if (seg.href) {
      // Right after a URL that is not a link, a bare one would join it.
      out += linkText(seg as Segment & { href: string }, following, OPEN_URL.test(run));
      run = "";
    } else {
      out += seg.plain ? plainText(seg.text) : escapeText(seg.text);
      run += seg.text;
    }
  });
  return bold ? out + "**" : out;
}

/** Text whose first URL must not be read back as a link. */
function plainText(text: string): string {
  const url = findBareUrls(text)[0];
  if (!url) return escapeText(text);
  const colon = text.indexOf(":", url.start);
  return `${escapeText(text.slice(0, colon))}\\${escapeText(text.slice(colon))}`;
}

/** A link whose text is its own URL is written bare, when it would be read
 *  back as exactly that link; otherwise `[text](url)`. `inUrl`: the text
 *  before it ends inside a URL. */
function linkText(seg: Segment & { href: string }, following: string, inUrl: boolean): string {
  if (!inUrl && seg.text === seg.href && !/[\\*[\]]/.test(seg.href)) {
    const m = (seg.href + following).match(new RegExp("^" + BARE_URL.source));
    if (m && trimUrl(m[0]) === seg.href) return seg.href;
  }
  const url = seg.href.replace(/[()\s]/g, (c) => "%" + c.charCodeAt(0).toString(16).toUpperCase().padStart(2, "0"));
  return `[${escapeText(seg.text)}](${url})`;
}

/** Joins neighbours with the same style and drops empty pieces. */
function merge(line: Line): Line {
  const out: Line = [];
  for (const seg of line) {
    if (!seg.text) continue;
    const prev = out[out.length - 1];
    // Two plain URLs stay apart: only the first one of a piece is plain.
    const apart = prev?.plain !== seg.plain || (seg.plain && findBareUrls(seg.text).length > 0);
    if (prev && prev.bold === seg.bold && prev.href === seg.href && !apart) prev.text += seg.text;
    else out.push({ ...seg });
  }
  return out;
}

// ---------------------------------------------------------------- DOM ↔ lines

/** The parts of a DOM node the conversion reads (real nodes or test fakes). */
export interface DomNode {
  nodeType: number;
  nodeName: string;
  nodeValue: string | null;
  childNodes: ArrayLike<DomNode>;
  getAttribute?(name: string): string | null;
  style?: { fontWeight?: string };
}

const BLOCKS = new Set([
  "DIV", "P", "LI", "UL", "OL", "H1", "H2", "H3", "H4", "H5", "H6",
  "BLOCKQUOTE", "PRE", "SECTION", "ARTICLE", "HEADER", "FOOTER", "TABLE", "TR",
]);
const SKIPPED = new Set(["SCRIPT", "STYLE", "TEMPLATE", "TITLE", "META", "LINK"]);

export function linesFromDom(root: DomNode): Line[] {
  const lines: Line[] = [[]];
  const current = () => lines[lines.length - 1];
  const hasText = () => current().length > 0;

  const walkChildren = (node: DomNode, bold: boolean, href: string | null, plain: boolean) => {
    const kids = Array.from(node.childNodes);
    let last = kids.length - 1;
    while (last >= 0 && kids[last].nodeType === 3 && !kids[last].nodeValue) last--;
    kids.forEach((kid, i) => walk(kid, bold, href, plain, i === last));
  };

  const walk = (node: DomNode, bold: boolean, href: string | null, plain: boolean, isLast: boolean) => {
    if (node.nodeType === 3) {
      const text = (node.nodeValue ?? "").replace(/\u00a0/g, " ").replace(/[\u200b\ufeff]/g, "");
      if (text) current().push(plain && !href ? { text, bold, href, plain } : { text, bold, href });
      return;
    }
    if (node.nodeType !== 1) return;
    const name = node.nodeName.toUpperCase();
    if (SKIPPED.has(name)) return;
    if (name === "BR") {
      // A <br> that ends a line with text in it only keeps the line open
      // for the caret; it does not add an empty line.
      if (!(isLast && hasText())) lines.push([]);
      return;
    }
    const block = BLOCKS.has(name);
    if (block && hasText()) lines.push([]);

    let b = bold || name === "B" || name === "STRONG" || /^H[1-6]$/.test(name);
    const weight = node.style?.fontWeight;
    if (weight) b = weight === "bold" || weight === "bolder" || Number(weight) >= 600;
    const h = name === "A" ? (safeHref(node.getAttribute?.("href")) ?? href) : href;

    walkChildren(node, b, h, plain || (node.getAttribute?.(PLAIN_URL) ?? null) !== null);
    if (block && hasText()) lines.push([]);
  };

  walkChildren(root, false, null, false);
  if (lines.length > 1 && !hasText()) lines.pop();
  return lines.map(merge);
}

/** Shows `lines` in an editable element: one <div> per line.
 *  (Tests pass small fakes for `el` and `doc`.) */
export function renderInto(el: HTMLElement, lines: Line[], doc: Document): void {
  el.replaceChildren();
  if (lines.length === 1 && lines[0].length === 0) return;
  const divs = lines.map((line) => {
    const div = doc.createElement("div");
    if (line.length === 0) div.append(doc.createElement("br"));
    for (const seg of line) {
      let node: Node = doc.createTextNode(seg.text);
      if (seg.href) {
        const a = doc.createElement("a");
        a.setAttribute("href", seg.href);
        a.append(node);
        node = a;
      } else if (seg.plain) {
        const span = doc.createElement("span");
        span.setAttribute(PLAIN_URL, "");
        span.append(node);
        node = span;
      }
      if (seg.bold) {
        const b = doc.createElement("b");
        b.append(node);
        node = b;
      }
      div.append(node);
    }
    return div;
  });
  el.replaceChildren(...divs);
}

export const toMarkdown = (root: DomNode): string => serialize(linesFromDom(root));
