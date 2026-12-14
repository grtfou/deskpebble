import { getCurrentWindow } from "@tauri-apps/api/window";

/**
 * Adds the move/resize handles used in unlocked mode to a desktop window.
 * Phase 1 will connect this to the global lock state.
 */
export function installFrame(panel: HTMLElement, unlocked = true): void {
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

  panel.append(drag, grip);
  document.body.classList.toggle("unlocked", unlocked);
}
