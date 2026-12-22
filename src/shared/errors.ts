import { invoke } from "@tauri-apps/api/core";

/**
 * Sends page errors to the app's log file
 * (macOS: ~/Library/Logs/com.deskpebble.desktop/deskpebble.log), since
 * release builds have no developer tools. Import this first in each page.
 */
export function reportError(message: string): void {
  void invoke("report_error", { message }).catch(() => {});
}

function describe(reason: unknown): string {
  if (reason instanceof Error) return `${reason.message}\n${reason.stack ?? ""}`;
  return typeof reason === "string" ? reason : JSON.stringify(reason);
}

window.addEventListener("error", (e) => reportError(`${e.message} (${e.filename}:${e.lineno}:${e.colno})`));
window.addEventListener("unhandledrejection", (e) => reportError(`unhandled: ${describe(e.reason)}`));
