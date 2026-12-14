import { test } from "node:test";
import assert from "node:assert/strict";
import { monthGrid, weekOfYear } from "../src/shared/dates.ts";

const day = (s: string) => {
  const [y, m, d] = s.split("-").map(Number);
  return new Date(y, m - 1, d);
};

test("week numbers: week 1 is the Sunday-start week holding January 1", () => {
  const cases: [string, number][] = [
    ["2026-12-13", 51],
    ["2026-12-20", 52],
    ["2026-12-27", 1],
    ["2025-12-28", 1],
    ["2023-01-01", 1],
    ["2022-12-25", 53],
    ["2021-01-03", 2],
    ["2020-12-27", 1],
  ];
  for (const [sunday, week] of cases) assert.equal(weekOfYear(day(sunday)), week, sunday);
});

test("month grid: 42 days from the Sunday on or before the 1st", () => {
  const grid = monthGrid(2026, 11, day("2026-12-14"));
  assert.equal(grid.length, 42);
  assert.equal(grid[0].date.getDay(), 0);
  assert.equal(grid[0].date.getDate(), 29); // 2026-11-29
  assert.equal(grid.filter((c) => c.inMonth).length, 31);
  assert.deepEqual(
    grid.filter((c) => c.isToday).map((c) => c.date.getDate()),
    [14],
  );
});

test("month grid: leap February", () => {
  const grid = monthGrid(2024, 1, day("2024-01-01"));
  assert.equal(grid.filter((c) => c.inMonth).length, 29);
});
