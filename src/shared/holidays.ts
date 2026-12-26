/**
 * How the calendar and the hover popup show public holidays. Which days
 * are holidays is worked out on the Rust side (src-tauri/src/holidays/).
 */

import type { Holiday } from "./api";

export const COUNTRY_NAMES: Record<Holiday["country"], string> = { taiwan: "台灣", japan: "日本" };

/** Classes and marks of a date cell: a line at the bottom for each country
 *  (side by side when both have a holiday); a day off in Taiwan also has a
 *  red number, like a Sunday. The markup holds nothing from the data. */
export function holidayMarks(holidays: readonly Holiday[]): { classes: string[]; html: string } {
  const taiwan = holidays.some((h) => h.country === "taiwan");
  const japan = holidays.some((h) => h.country === "japan");
  const classes = [];
  if (taiwan) classes.push("tw-off");
  if (taiwan && japan) classes.push("two-off");
  return { classes, html: (taiwan ? '<i class="hol tw"></i>' : "") + (japan ? '<i class="hol jp"></i>' : "") };
}

/** "中秋節", or "中秋節（推算）" for a day that is not announced yet. */
export function holidayText(holiday: Holiday): string {
  return holiday.forecast ? `${holiday.name}（推算）` : holiday.name;
}
