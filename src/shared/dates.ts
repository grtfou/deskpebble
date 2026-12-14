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
