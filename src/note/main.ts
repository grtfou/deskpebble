import { installFrame } from "../shared/frame";

const panel = document.getElementById("panel")!;
const body = document.getElementById("body")!;

// Cmd+B on macOS, Ctrl+B on Windows. Match the physical key (e.code) so the
// shortcut works whatever input method or keyboard layout is active.
body.addEventListener("keydown", (e) => {
  if (e.isComposing) return;
  const mod = e.metaKey || e.ctrlKey;
  const isB = e.code === "KeyB" || e.key.toLowerCase() === "b";
  if (mod && !e.shiftKey && !e.altKey && isB) {
    e.preventDefault();
    document.execCommand("bold");
  }
});

// Never let a link navigate the note window itself. Phase 3 opens links in
// the default browser instead.
body.addEventListener("click", (e) => {
  if ((e.target as Element).closest("a")) e.preventDefault();
});

installFrame(panel);
