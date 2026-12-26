import assert from "node:assert/strict";
import test from "node:test";
import type { Holiday } from "../src/shared/api.ts";
import { holidayMarks, holidayText } from "../src/shared/holidays.ts";

const holiday = (country: Holiday["country"], name = "x", forecast = false): Holiday => ({
  date: "2027-01-01",
  country,
  name,
  forecast,
});

test("no holiday: no mark", () => {
  assert.deepEqual(holidayMarks([]), { classes: [], html: "" });
});

test("a line for each country; a red number only for Taiwan", () => {
  assert.deepEqual(holidayMarks([holiday("taiwan")]), { classes: ["tw-off"], html: '<i class="hol tw"></i>' });
  assert.deepEqual(holidayMarks([holiday("japan")]), { classes: [], html: '<i class="hol jp"></i>' });
  assert.deepEqual(holidayMarks([holiday("taiwan"), holiday("japan")]), {
    classes: ["tw-off", "two-off"],
    html: '<i class="hol tw"></i><i class="hol jp"></i>',
  });
});

test("a holiday's name never becomes markup", () => {
  assert.ok(!holidayMarks([holiday("taiwan", "<img src=x>")]).html.includes("img"));
});

test("a day that is not announced yet says so", () => {
  assert.equal(holidayText(holiday("taiwan", "國慶日")), "國慶日");
  assert.equal(holidayText(holiday("taiwan", "國慶日", true)), "國慶日（推算）");
});
