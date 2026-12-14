import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type Settings } from "./api";

/**
 * Adds the unlocked-mode controls to a desktop window: a drag strip on top,
 * a resize grip at the bottom-right and a "lock" button. They show only
 * while unlocked; the lock state is shared by all windows.
 * Resolves with the settings once the window shows the right state.
 */
export async function installFrame(panel: HTMLElement): Promise<Settings> {
  const drag = document.createElement("div");
  drag.className = "frame-drag";
  drag.setAttribute("data-tauri-drag-region", "");

  const grip = document.createElement("div");
  grip.className = "frame-resize";
  grip.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    e.preventDefault();
    void getCurrentWindow().startResizeDragging("SouthEast");
  });

  const lock = document.createElement("button");
  lock.className = "frame-lock";
  lock.textContent = "🔒 固定位置";
  lock.title = "鎖定所有視窗的位置（可從選單列圖示解鎖）";
  lock.addEventListener("click", () => void api.setLocked(true));

  panel.append(drag, grip, lock);

  const showLocked = (locked: boolean) => document.body.classList.toggle("unlocked", !locked);
  await listen<boolean>("lock-changed", (e) => showLocked(e.payload));
  const settings = await api.getSettings();
  showLocked(settings.locked);
  return settings;
}
