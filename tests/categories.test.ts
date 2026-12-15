import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { CATEGORIES, badge, dayCategories, findCategory } from "../src/shared/categories.ts";

const ids = (list: readonly { id: string }[]) => list.map((c) => c.id);
const ev = (category: string | null) => ({ category });

test("the pages and the Rust side know the same categories, in the same order", () => {
  const model = readFileSync(new URL("../src-tauri/src/model.rs", import.meta.url), "utf8");
  const list = model.match(/EVENT_CATEGORIES: \[&str; (\d+)\] =\s*\[([^\]]*)\]/);
  assert.ok(list, "EVENT_CATEGORIES not found in model.rs");
  const rust = [...list[2].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(ids(CATEGORIES), rust);
  assert.equal(rust.length, Number(list[1]));
});

test("every category has its own name and a colour", () => {
  assert.equal(new Set(CATEGORIES.map((c) => c.name)).size, CATEGORIES.length);
  assert.equal(new Set(CATEGORIES.map((c) => c.color)).size, CATEGORIES.length);
  for (const c of CATEGORIES) assert.match(c.color, /^#[0-9a-f]{6}$/, c.id);
});

test("a day's categories: each once, in the fixed order, unknown ones left out", () => {
  assert.deepEqual(ids(dayCategories([])), []);
  assert.deepEqual(ids(dayCategories([ev(null), ev(null)])), []);
  assert.deepEqual(ids(dayCategories([ev("shopping"), ev(null), ev("travel"), ev("shopping")])), ["travel", "shopping"]);
  assert.deepEqual(ids(dayCategories([ev("personal"), ev("important")])), ["important", "personal"]);
  assert.deepEqual(ids(dayCategories([ev("birthday"), ev("work")])), ["work"]);
});

test("finding a category by id", () => {
  assert.equal(findCategory("party")?.name, "派對");
  assert.equal(findCategory(null), undefined);
  assert.equal(findCategory(""), undefined);
  assert.equal(findCategory("Party"), undefined);
});

test("every badge is a complete SVG in its colour", () => {
  for (const c of CATEGORIES) {
    const svg = badge(c, "x");
    assert.match(svg, /^<svg class="x" viewBox="0 0 24 24"[^>]*>/, c.id);
    assert.ok(svg.endsWith("</svg>"), c.id);
    assert.ok(svg.includes(`fill="${c.color}"`), c.id);
    assert.ok(!/undefined|\$\{/.test(svg), c.id);
    // Every element is closed: <a .../> or a matching </a>.
    const opened = [...svg.matchAll(/<([a-z]+)\b[^>]*?(\/?)>/g)].filter((m) => !m[2]).map((m) => m[1]);
    const closed = [...svg.matchAll(/<\/([a-z]+)>/g)].map((m) => m[1]);
    assert.deepEqual(opened.sort(), closed.sort(), c.id);
  }
});
