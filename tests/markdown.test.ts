import { test } from "node:test";
import assert from "node:assert/strict";
import { linesFromDom, parse, renderInto, serialize, toMarkdown } from "../src/shared/markdown.ts";

// ---- a tiny fake DOM, enough for the conversion code

type Fake = {
  nodeType: number;
  nodeName: string;
  nodeValue: string | null;
  childNodes: Fake[];
  attrs: Record<string, string>;
  style: { fontWeight?: string };
  getAttribute(name: string): string | null;
  setAttribute(name: string, value: string): void;
  append(...nodes: Fake[]): void;
  replaceChildren(...nodes: Fake[]): void;
};

function el(name: string, attrs: Record<string, string> = {}, ...kids: (Fake | string)[]): Fake {
  const node: Fake = {
    nodeType: 1,
    nodeName: name.toUpperCase(),
    nodeValue: null,
    childNodes: kids.map((k) => (typeof k === "string" ? text(k) : k)),
    attrs: { ...attrs },
    style: attrs.weight ? { fontWeight: attrs.weight } : {},
    getAttribute: (n) => node.attrs[n] ?? null,
    setAttribute: (n, v) => void (node.attrs[n] = v),
    append: (...n) => void node.childNodes.push(...n),
    replaceChildren: (...n) => void (node.childNodes = [...n]),
  };
  return node;
}

function text(s: string): Fake {
  return { nodeType: 3, nodeName: "#text", nodeValue: s, childNodes: [] } as unknown as Fake;
}

const doc = { createElement: (name: string) => el(name), createTextNode: text };
const root = (...kids: (Fake | string)[]) => el("div", {}, ...kids);

/** Markdown → DOM (as the note shows it) → Markdown. */
function throughEditor(md: string): string {
  const body = root();
  renderInto(body as never, parse(md), doc as never);
  return toMarkdown(body);
}

// ---- round trips

const canonical = [
  "",
  "純文字",
  "**採買**\n牛奶、雞蛋\n[食譜](https://example.com)",
  "a\n\nb",
  "a\n",
  "\n",
  "**粗體** 和 \\*星號\\* 和 \\[方括號\\] 和 \\\\",
  "**[粗體連結](https://a.com)** 後面",
  "看 https://example.com/x?y=1 這裡",
  "句尾的網址 https://example.com.",
  "https://a.com中文緊接",
  "[寫信](mailto:me@example.com)",
  "**一半粗體[連結](https://a.com)**[另一半](https://a.com)",
];

for (const md of canonical) {
  test(`round trip: ${JSON.stringify(md)}`, () => {
    assert.equal(serialize(parse(md)), md, "text → lines → text");
    assert.equal(throughEditor(md), md, "text → editor → text");
  });
}

test("bare URLs become links", () => {
  assert.deepEqual(parse("看 https://example.com/a. 好"), [
    [
      { text: "看 ", bold: false, href: null },
      { text: "https://example.com/a", bold: false, href: "https://example.com/a" },
      { text: ". 好", bold: false, href: null },
    ],
  ]);
});

test("a link followed by URL characters is written in brackets", () => {
  const lines = [
    [
      { text: "https://a.com", bold: false, href: "https://a.com" },
      { text: "abc", bold: false, href: null },
    ],
  ];
  const md = serialize(lines);
  assert.equal(md, "[https://a.com](https://a.com)abc");
  assert.deepEqual(parse(md), lines);
});

test("parentheses and spaces in link URLs are encoded", () => {
  const md = serialize([[{ text: "a", bold: false, href: "https://x.com/(1) b" }]]);
  assert.equal(md, "[a](https://x.com/%281%29%20b)");
  assert.equal(parse(md)[0][0].href, "https://x.com/%281%29%20b");
});

test("unsafe links are dropped", () => {
  assert.deepEqual(parse("[x](javascript:alert)"), [[{ text: "[x](javascript:alert)", bold: false, href: null }]]);
  const dom = root(el("a", { href: "javascript:alert(1)" }, "點我"));
  assert.equal(toMarkdown(dom), "點我");
});

test("unclosed bold runs to the end of its line only", () => {
  assert.deepEqual(parse("**a\nb"), [[{ text: "a", bold: true, href: null }], [{ text: "b", bold: false, href: null }]]);
});

// ---- the HTML that WebKit and Chromium produce while editing

test("WebKit lines: text, then <div> per line, <div><br></div> for empty lines", () => {
  const dom = root("first", el("div", {}, "second"), el("div", {}, el("br")), el("div", {}, "fourth"));
  assert.equal(toMarkdown(dom), "first\nsecond\n\nfourth");
});

test("<br> lines", () => {
  assert.equal(toMarkdown(root("a", el("br"), "b")), "a\nb");
  assert.equal(toMarkdown(root("a", el("br"), el("br"))), "a\n");
  assert.equal(toMarkdown(root(el("div", {}, "a", el("br")))), "a");
  assert.equal(toMarkdown(root(el("p", {}, "a"), el("p", {}, "b"))), "a\nb");
});

test("bold from <b>, <strong> and font-weight; un-bolded spans", () => {
  assert.equal(toMarkdown(root(el("strong", {}, "a"), el("span", { weight: "700" }, "b"))), "**ab**");
  assert.equal(toMarkdown(root(el("b", {}, "a", el("span", { weight: "normal" }, "b")))), "**a**b");
});

test("non-breaking and zero-width spaces, scripts", () => {
  const nbsp = String.fromCharCode(0xa0);
  const zwsp = String.fromCharCode(0x200b);
  assert.equal(toMarkdown(root(`a${nbsp}${nbsp}b${zwsp}`, el("script", {}, "x()"))), "a  b");
});

test("an empty editor is an empty note", () => {
  assert.equal(toMarkdown(root()), "");
  assert.deepEqual(linesFromDom(root(el("div", {}, el("br")))), [[]]);
});

// ---- typing and the link box

test("bare URLs in typed text", async () => {
  const { findBareUrls } = await import("../src/shared/markdown.ts");
  assert.deepEqual(findBareUrls("看 https://a.tw/x。然後 http://b.com, 好"), [
    { start: 2, end: 16 },
    { start: 20, end: 32 },
  ]);
  assert.deepEqual(findBareUrls("https:// 不算"), []);
});

test("the link box accepts addresses without a scheme", async () => {
  const { linkFromInput } = await import("../src/shared/markdown.ts");
  assert.equal(linkFromInput(" example.com/a "), "https://example.com/a");
  assert.equal(linkFromInput("http://x.tw"), "http://x.tw");
  assert.equal(linkFromInput("me@example.com"), "mailto:me@example.com");
  assert.equal(linkFromInput("mailto:me@example.com"), "mailto:me@example.com");
  assert.equal(linkFromInput("localhost:3000"), "https://localhost:3000");
  assert.equal(linkFromInput("javascript:alert(1)"), null);
  assert.equal(linkFromInput("file:///etc/passwd"), null);
  assert.equal(linkFromInput("has space.com"), null);
  assert.equal(linkFromInput(""), null);
});
