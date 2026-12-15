import { invoke } from "@tauri-apps/api/core";

/** Mirrors `model::Settings` on the Rust side. */
export interface Settings {
  locked: boolean;
  calendar: { opacity: number };
  noteOpacity: number;
}

/** Mirrors `model::Event`. */
export interface EventItem {
  id: string;
  date: string;
  time: string | null;
  title: string;
  note: string | null;
  /** An id from `categories.ts`, or null. */
  category: string | null;
}

export interface EventInput {
  id: string | null;
  date: string;
  time: string | null;
  title: string;
  note: string | null;
  category: string | null;
}

export interface CellRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface TooltipContent {
  seq: number;
  date: string;
  events: EventItem[];
}

export interface NoteView {
  content: string;
  color: string;
}

/** Typed wrappers for the Rust commands (`commands.rs`). */
export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setLocked: (locked: boolean) => invoke<void>("set_locked", { locked }),
  showCalendarMenu: () => invoke<void>("show_calendar_menu"),
  getNote: (id: string) => invoke<NoteView>("get_note", { id }),
  saveNoteContent: (id: string, content: string) => invoke<void>("save_note_content", { id, content }),
  showNoteMenu: (id: string, inLink: boolean) => invoke<void>("show_note_menu", { id, inLink }),
  openLink: (url: string) => invoke<void>("open_link", { url }),
  listEvents: (from: string, to: string) => invoke<EventItem[]>("list_events", { from, to }),
  saveEvent: (event: EventInput) => invoke<EventItem>("save_event", { event }),
  deleteEvent: (id: string) => invoke<void>("delete_event", { id }),
  openEditor: (date: string) => invoke<void>("open_editor", { date }),
  showTooltip: (date: string, cell: CellRect) => invoke<void>("show_tooltip", { date, cell }),
  hideTooltip: () => invoke<void>("hide_tooltip"),
  tooltipReady: () => invoke<TooltipContent | null>("tooltip_ready"),
  placeTooltip: (seq: number, width: number, height: number) => invoke<void>("place_tooltip", { seq, width, height }),
};
