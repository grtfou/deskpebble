import "../shared/errors";
import { installFrame } from "../shared/frame";
import { WEEKDAYS, isoDate, monthGrid, weekOfYear } from "../shared/dates";

const panel = document.getElementById("panel")!;
const title = document.getElementById("title")!;
const grid = document.getElementById("grid") as HTMLTableElement;

let view = new Date();
view.setDate(1);

function render(): void {
  const year = view.getFullYear();
  const month = view.getMonth();
  title.textContent = `${year} 年 ${month + 1} 月`;

  const head = `<tr><th class="wk"></th>${WEEKDAYS.map((d, i) => `<th class="${i === 0 ? "sun" : ""}">${d}</th>`).join("")}</tr>`;
  const cells = monthGrid(year, month);
  let rows = "";
  for (let r = 0; r < 6; r++) {
    rows += `<tr><td class="wk">${weekOfYear(cells[r * 7].date)}</td>`;
    for (let c = 0; c < 7; c++) {
      const cell = cells[r * 7 + c];
      const cls = [c === 0 ? "sun" : "", cell.inMonth ? "" : "out", cell.isToday ? "today" : ""].join(" ").trim();
      rows += `<td class="${cls}" data-date="${isoDate(cell.date)}"><span>${cell.date.getDate()}</span></td>`;
    }
    rows += "</tr>";
  }
  grid.innerHTML = head + rows;
}

document.getElementById("prev")!.addEventListener("click", () => {
  view = new Date(view.getFullYear(), view.getMonth() - 1, 1);
  render();
});
document.getElementById("next")!.addEventListener("click", () => {
  view = new Date(view.getFullYear(), view.getMonth() + 1, 1);
  render();
});
title.addEventListener("click", () => {
  view = new Date();
  view.setDate(1);
  render();
});

render();
void installFrame(panel).then((settings) => {
  panel.style.setProperty("--bg-alpha", String(settings.calendar.opacity));
});
