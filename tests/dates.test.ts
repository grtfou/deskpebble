import { test } from "node:test";
import assert from "node:assert/strict";
import {
  addDays,
  byDay,
  fullRange,
  localTime,
  monthGrid,
  monthlyRange,
  shortRange,
  spanText,
  weekOfYear,
} from "../src/shared/dates.ts";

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

test("day headings and ISO dates", async () => {
  const { dayHeading, fromIso, msToDayCheck } = await import("../src/shared/dates.ts");
  assert.equal(dayHeading(fromIso("2026-12-14")), "12 月 14 日（一）");
  assert.equal(dayHeading(fromIso("2026-12-13")), "12 月 13 日（日）");
  // 23:59:30 → just past midnight; 10:00 → capped at one hour.
  assert.equal(msToDayCheck(new Date(2026, 11, 14, 23, 59, 30)), 31_000);
  assert.equal(msToDayCheck(new Date(2026, 11, 14, 10, 0, 0)), 3_600_000);
});

test("adding days goes over months, years and leap days", () => {
  assert.equal(addDays("2026-12-24", 1), "2026-12-25");
  assert.equal(addDays("2026-12-31", 1), "2027-01-01");
  assert.equal(addDays("2028-02-28", 1), "2028-02-29");
  assert.equal(addDays("2026-02-28", 1), "2026-03-01");
  // A year of single steps misses no day, also where the clocks change.
  let day = "2026-01-01";
  for (let i = 0; i < 365; i++) day = addDays(day, 1);
  assert.equal(day, "2027-01-01");
});

test("an event is on each of its days, only within the days on view", () => {
  const holiday = { start: "2026-12-24", end: "2026-12-31" };
  const dentist = { start: "2026-12-26", end: "2026-12-26" };
  const days = byDay([holiday, dentist], "2026-11-29", "2027-01-09");
  assert.deepEqual([...days.keys()].sort(), [24, 25, 26, 27, 28, 29, 30, 31].map((d) => `2026-12-${d}`));
  assert.deepEqual(days.get("2026-12-26"), [holiday, dentist]);
  assert.deepEqual(days.get("2026-12-31"), [holiday]);
  // Cut off at both ends of the view.
  const long = { start: "2020-01-01", end: "9999-12-31" };
  assert.equal(byDay([long], "2026-11-29", "2027-01-09").size, 42);
  assert.deepEqual([...byDay([holiday], "2026-12-27", "2026-12-28").keys()], ["2026-12-27", "2026-12-28"]);
  assert.equal(byDay([], "2026-12-01", "2026-12-31").size, 0);
});

test("date ranges as text", () => {
  assert.equal(shortRange("2026-03-05", null), "03/05");
  assert.equal(shortRange("2026-12-24", "2026-12-31"), "12/24–12/31");
  assert.equal(fullRange("2026-12-22", null), "2026/12/22");
  assert.equal(fullRange("2026-12-24", "2026-12-31"), "2026/12/24–12/31");
  assert.equal(fullRange("2026-12-30", "2027-01-02"), "2026/12/30–2027/01/02");
  const e = { start: "2026-12-24", end: "2026-12-24", repeat: null };
  assert.equal(spanText(e), "");
  assert.equal(spanText({ ...e, end: "2026-12-31" }), "12/24–12/31");
  assert.equal(spanText({ ...e, repeat: "yearly" }), "每年");
  assert.equal(spanText({ ...e, end: "2026-12-31", repeat: "yearly" }), "12/24–12/31 · 每年");
});

test("a monthly event: its day of the month, without a month", () => {
  assert.equal(monthlyRange("2027-01-31", null), "31 日");
  assert.equal(monthlyRange("2027-01-05", "2027-01-05"), "5 日");
  assert.equal(monthlyRange("2027-01-30", "2027-02-01"), "30 日–1 日");
  const e = { date: "2027-01-30", endDate: "2027-02-01", repeat: "monthly" };
  assert.match(spanText(e as Parameters<typeof spanText>[0]), /每月$/);
});

test("a time in UTC is shown in this computer's time", () => {
  const t = new Date(2026, 11, 30, 4, 5, 6);
  assert.equal(localTime(t.toISOString().replace(".000", "")), "2026/12/30 04:05");
});
