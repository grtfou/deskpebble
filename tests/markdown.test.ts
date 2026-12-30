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

// ---- a URL whose link was removed

const plain = (t: string, bold = false) => ({ text: t, bold, href: null, plain: true as const });

test("a plain URL stays plain after saving and reading", () => {
  assert.deepEqual(parse("看 https\\://a.com/x 和 https://b.com"), [
    [
      { text: "看 ", bold: false, href: null },
      plain("https://a.com/x"),
      { text: " 和 ", bold: false, href: null },
      { text: "https://b.com", bold: false, href: "https://b.com" },
    ],
  ]);
  for (const md of ["https\\://a.com", "**https\\://a.com** 好", "https\\://a.com https\\://b.com", "http\\://a.com/\\*x"]) {
    assert.equal(serialize(parse(md)), md);
    assert.equal(throughEditor(md), md);
  }
});

test("only the first URL of a plain piece is plain", () => {
  const span = el("span", { "data-plain-url": "" }, "看 https://a.com 和 https://b.com");
  assert.equal(toMarkdown(root(span)), "看 https\\://a.com 和 https://b.com");
  // Text without a URL needs no mark; a link inside is still a link.
  assert.equal(toMarkdown(root(el("span", { "data-plain-url": "" }, "文字"))), "文字");
  assert.equal(
    toMarkdown(root(el("span", { "data-plain-url": "" }, el("a", { href: "https://a.com" }, "https://a.com")))),
    "https://a.com",
  );
  // A piece split into several text nodes is still one.
  assert.equal(toMarkdown(root(el("span", { "data-plain-url": "" }, "https", "://a.com"))), "https\\://a.com");
});

test("a link right after a plain URL stays a link", () => {
  const span = el("span", { "data-plain-url": "" }, "https://a.com");
  const link = el("a", { href: "https://b.com" }, "https://b.com");
  const md = "https\\://a.com[https://b.com](https://b.com)";
  assert.equal(toMarkdown(root(span, link)), md);
  assert.equal(serialize(parse(md)), md);
  // Also when more was typed in between; not when the URL has ended.
  assert.equal(toMarkdown(root(span, "/x", link)), "https\\://a.com/x[https://b.com](https://b.com)");
  assert.equal(toMarkdown(root(span, " ", link)), "https\\://a.com https://b.com");
  assert.equal(toMarkdown(root("https://", link)), "https://[https://b.com](https://b.com)");
  assert.equal(toMarkdown(root(link, ".", span)), "[https://b.com](https://b.com).https\\://a.com");
});

test("a backslash the user typed before a colon is kept", () => {
  assert.equal(toMarkdown(root("a\\://b")), "a\\\\://b");
  assert.equal(throughEditor("https\\\\://a.com"), "https\\\\://a.com");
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

test("a closing parenthesis belongs to a bare URL only when it opened in it", async () => {
  const { findBareUrls } = await import("../src/shared/markdown.ts");
  const urls = (text: string) => findBareUrls(text).map(({ start, end }) => text.slice(start, end));
  assert.deepEqual(urls("https://example.com/Mercury_(planet)"), ["https://example.com/Mercury_(planet)"]);
  assert.deepEqual(urls("(https://example.com/a_(b))."), ["https://example.com/a_(b)"]);
  assert.deepEqual(urls("(見 https://example.com/x)"), ["https://example.com/x"]);
  for (const md of ["https://example.com/a_(b)", "看 (https://example.com/a_(b)). 好"]) assert.equal(throughEditor(md), md);
  // A link saved without its ")" by an older version stays what it was.
  const cut = [[
    { text: "https://example.com/a_(b", bold: false, href: "https://example.com/a_(b" },
    { text: ")", bold: false, href: null },
  ]];
  assert.equal(serialize(cut), "[https://example.com/a_(b](https://example.com/a_%28b))");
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

test("list marks at the start of a line stay as they are", () => {
  for (const md of [
    "- [ ] 牛奶",
    "- [x] 蛋",
    "- 麵包",
    "\\- 不是清單",
    "- ",
    "- [x] ",
    "- [ ] **重要** 的事",
    "- [x] [店](https://shop.example/a) 買的",
    "- https://shop.example/a",
    "**買菜**\n- [ ] 牛奶\n- [x] 蛋\n\n- 麵包\n文字",
  ]) {
    assert.equal(throughEditor(md), md);
    assert.equal(throughEditor(throughEditor(md)), md);
  }
});

test("a list mark is never bold, and is one only at the start of a line", () => {
  const save = (...kids: (Fake | string)[]) => toMarkdown(root(el("div", {}, ...kids)) as unknown as HTMLElement);
  assert.equal(save(el("b", {}, "- [x] 蛋")), "- [x] **蛋**");
  assert.equal(save(el("b", {}, "- ["), "x] 蛋"), "- [x] 蛋");
  assert.equal(save(el("b", {}, "- 麵"), "包"), "- **麵**包");
  assert.equal(save("買 - [x] 蛋"), "買 - \\[x\\] 蛋");
  assert.equal(save("-[x] 蛋"), "-\\[x\\] 蛋");
  assert.equal(save("- [y] 蛋"), "- \\[y\\] 蛋");
});
