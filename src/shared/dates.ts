export interface DayCell {
  date: Date;
  inMonth: boolean;
  isToday: boolean;
}

export const WEEKDAYS = ["日", "一", "二", "三", "四", "五", "六"];

export function sameDay(a: Date, b: Date): boolean {
  return a.getFullYear() === b.getFullYear() && a.getMonth() === b.getMonth() && a.getDate() === b.getDate();
}

/** Local date as YYYY-MM-DD (no time-zone conversion). */
export function isoDate(d: Date): string {
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${d.getFullYear()}-${m}-${day}`;
}

/**
 * Week number of a calendar row that starts on `sunday`.
 * Week 1 is the week (Sunday–Saturday) that contains January 1, so a row
 * that spans New Year counts as week 1 of the new year.
 */
export function weekOfYear(sunday: Date): number {
  const saturday = new Date(sunday.getFullYear(), sunday.getMonth(), sunday.getDate() + 6);
  const year = saturday.getFullYear();
  const jan1 = new Date(year, 0, 1);
  const firstSunday = new Date(year, 0, 1 - jan1.getDay());
  const days = Math.round((sunday.getTime() - firstSunday.getTime()) / 86_400_000);
  return Math.floor(days / 7) + 1;
}

/**
 * The 6×7 grid for a month view, weeks starting on Sunday.
 * `month` is 0-based, as in Date.
 */
export function monthGrid(year: number, month: number, today: Date = new Date()): DayCell[] {
  const first = new Date(year, month, 1);
  const cells: DayCell[] = [];
  for (let i = 0; i < 42; i++) {
    const date = new Date(year, month, 1 - first.getDay() + i);
    cells.push({ date, inMonth: date.getMonth() === month, isToday: sameDay(date, today) });
  }
  return cells;
}

/** `YYYY-MM-DD` as a local date. */
export function fromIso(iso: string): Date {
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d);
}

/** "12 月 14 日（日）" */
export function dayHeading(d: Date): string {
  return `${d.getMonth() + 1} 月 ${d.getDate()} 日（${WEEKDAYS[d.getDay()]}）`;
}

/** Milliseconds until the next check for a new day: just past midnight,
 *  but never more than an hour, since timers can fire late after sleep. */
export function msToDayCheck(now: Date): number {
  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  return Math.min(midnight.getTime() - now.getTime() + 1000, 3_600_000);
}

/** The day `days` after a `YYYY-MM-DD` date. */
export function addDays(iso: string, days: number): string {
  const d = fromIso(iso);
  return isoDate(new Date(d.getFullYear(), d.getMonth(), d.getDate() + days));
}

/** Puts each item on every day it covers, within `from` to `to`
 *  (inclusive). Items of a day keep the order of `items`. */
export function byDay<T extends { start: string; end: string }>(
  items: readonly T[],
  from: string,
  to: string,
): Map<string, T[]> {
  const days = new Map<string, T[]>();
  for (const item of items) {
    const last = item.end < to ? item.end : to;
    for (let day = item.start > from ? item.start : from; day <= last; day = addDays(day, 1)) {
      const list = days.get(day);
      if (list) list.push(item);
      else days.set(day, [item]);
    }
  }
  return days;
}

/** "12/24", or "12/24–12/31" for several days. */
export function shortRange(start: string, end: string | null): string {
  const day = (iso: string) => iso.slice(5).replace("-", "/");
  return end && end !== start ? `${day(start)}–${day(end)}` : day(start);
}

/** "2026/12/24", "2026/12/24–12/31" or "2026/12/30–2027/01/02". */
export function fullRange(start: string, end: string | null): string {
  const full = (iso: string) => iso.replaceAll("-", "/");
  if (!end || end === start) return full(start);
  return `${full(start)}–${start.slice(0, 4) === end.slice(0, 4) ? full(end).slice(5) : full(end)}`;
}

/** "31 日", or "30 日–1 日" for several days: a monthly event, in no month of
 *  its own. */
export function monthlyRange(start: string, end: string | null): string {
  const day = (iso: string) => `${Number(iso.slice(8))} 日`;
  return end && end !== start ? `${day(start)}–${day(end)}` : day(start);
}

/** What sets an event apart from a plain one-day event: "12/24–12/31",
 *  "每月" (every month) or "每年" (every year), both, or "". */
export function spanText(e: { start: string; end: string; repeat: string | null }): string {
  const parts = [];
  if (e.start !== e.end) parts.push(shortRange(e.start, e.end));
  if (e.repeat === "monthly") parts.push("每月");
  if (e.repeat === "yearly") parts.push("每年");
  return parts.join(" · ");
}

/** "2026/12/30 14:05", in this computer's time, of a time in UTC. */
export function localTime(utc: string): string {
  const t = new Date(utc);
  const two = (n: number) => String(n).padStart(2, "0");
  return `${t.getFullYear()}/${t.getMonth() + 1}/${t.getDate()} ${two(t.getHours())}:${two(t.getMinutes())}`;
}
