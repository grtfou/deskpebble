import "../shared/errors";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type FoundImport } from "../shared/api";
import { localTime } from "../shared/dates";
import { mergeText, passwordProblem } from "./texts";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const pages = { home: $("home"), export: $("export"), open: $("open"), choose: $("choose") };
type Page = keyof typeof pages;

const newPassword = $<HTMLInputElement>("new-password");
const newPasswordAgain = $<HTMLInputElement>("new-password-again");
const password = $<HTMLInputElement>("password");
let page: Page = "home";

function show(next: Page): void {
  page = next;
  for (const [name, element] of Object.entries(pages)) element.hidden = name !== next;
  // A password stays no longer than its page.
  for (const input of [newPassword, newPasswordAgain, password]) input.value = "";
  say("");
  disarm();
  pages[next].querySelector("input")?.focus();
}

/** The error line of the page shown. */
function say(problem: string): void {
  pages[page].querySelector(".error")!.textContent = problem;
}

/** Runs one step with everything switched off meanwhile: working out the key
 *  takes a moment, and a second click must not start it twice. */
let busy = false;
async function run(button: HTMLButtonElement, working: string, step: () => Promise<void>): Promise<void> {
  if (busy) return;
  busy = true;
  say("");
  disarm();
  const label = button.textContent;
  button.textContent = working;
  const controls = [...document.querySelectorAll<HTMLButtonElement | HTMLInputElement>("button, input")];
  for (const control of controls) control.disabled = true;
  let problem = "";
  try {
    await step();
  } catch (err) {
    problem = String(err);
  }
  for (const control of controls) control.disabled = control === merge && !mergePossible;
  button.textContent = label;
  busy = false;
  if (problem) say(problem);
}

// What cannot be taken back takes two clicks: the first one asks, for 3 s.
let armed: { button: HTMLButtonElement; label: string; timer: number } | undefined;

function disarm(): void {
  if (!armed) return;
  window.clearTimeout(armed.timer);
  armed.button.textContent = armed.label;
  armed = undefined;
}

function twoClicks(button: HTMLButtonElement, label: string, question: string, action: () => void): void {
  button.textContent = label;
  button.addEventListener("click", () => {
    if (armed?.button === button) {
      disarm();
      action();
      return;
    }
    disarm();
    button.textContent = question;
    armed = { button, label, timer: window.setTimeout(disarm, 3000) };
  });
}

// ---------------------------------------------------------------- first page

async function goHome(): Promise<void> {
  const last = await api.lastImport();
  $("undo-section").hidden = last === null;
  if (last !== null) {
    $("undo-text").textContent =
      `回到 ${localTime(last)} 匯入之前的資料。那次匯入之後新增和修改的內容也會不見。`;
  }
  show("home");
}

for (const back of document.querySelectorAll(".back")) {
  back.addEventListener("click", () => {
    void api.forgetImport();
    void goHome();
  });
}

const undo = $<HTMLButtonElement>("undo");
twoClicks(undo, "復原上次匯入", "確定復原？", () => {
  void run(undo, "復原中…", async () => {
    await api.undoImport();
    await goHome();
  });
});

// ---------------------------------------------------------------- export

$("to-export").addEventListener("click", () => show("export"));

pages.export.addEventListener("submit", (e) => {
  e.preventDefault();
  const problem = passwordProblem(newPassword.value, newPasswordAgain.value);
  if (problem) {
    say(problem);
    return;
  }
  void run(pages.export.querySelector<HTMLButtonElement>("[type=submit]")!, "匯出中…", async () => {
    // Going back from choosing a place keeps the page and the password.
    if (await api.exportData(newPassword.value)) await goHome();
  });
});

// ---------------------------------------------------------------- import

const toImport = $<HTMLButtonElement>("to-import");
toImport.addEventListener("click", () => {
  void run(toImport, "選擇檔案…", async () => {
    const name = await api.chooseImport();
    if (name === null) return;
    $("file-name").textContent = name;
    show("open");
  }).then(() => {
    // Now that the fields work again.
    if (page === "open") password.focus();
  });
});

pages.open.addEventListener("submit", (e) => {
  e.preventDefault();
  void run(pages.open.querySelector<HTMLButtonElement>("[type=submit]")!, "開啟中…", async () => {
    offer(await api.openImport(password.value));
  }).then(() => {
    // Wrong: ready to be typed over.
    if (page === "open") password.select();
  });
});

const merge = $<HTMLButtonElement>("merge");
const replace = $<HTMLButtonElement>("replace");
let mergePossible = true;

function offer(found: FoundImport): void {
  show("choose");
  $("counts").textContent = `檔案裡有 ${found.events} 個事件、${found.notes} 張便條。`;
  const text = mergeText(found.merge);
  $("merge-text").textContent = text.text;
  mergePossible = text.possible;
  $("replace-text").textContent =
    `刪除這裡的 ${found.eventsHere} 個事件和 ${found.notesHere} 張便條，換成檔案裡的，透明度和國定假日的開關也是。`;
}

merge.addEventListener("click", () => {
  void run(merge, "合併中…", async () => {
    await api.runImport("merge");
    await goHome();
  });
});
twoClicks(replace, "取代全部", "確定取代全部？", () => {
  void run(replace, "取代中…", async () => {
    await api.runImport("replace");
    await goHome();
  });
});

document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !busy) void getCurrentWindow().close();
});

void goHome();
