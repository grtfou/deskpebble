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
  /** The (first) day. */
  date: string;
  /** The last day of a multi-day event (included), or null. */
  endDate: string | null;
  /** "monthly", "yearly" or null. */
  repeat: string | null;
  /** On each day of the event; null for all day. */
  time: string | null;
  title: string;
  note: string | null;
  /** An id from `categories.ts`, or null. */
  category: string | null;
}

/** Mirrors `occurrences::Occurrence`: one showing of an event. */
export interface Occurrence extends EventItem {
  /** First and last day of this showing (this month's or year's, for an event
   *  that repeats). */
  start: string;
  end: string;
}

/** Mirrors `holidays::Holiday`: a public holiday. */
export interface Holiday {
  date: string;
  country: "taiwan" | "japan";
  name: string;
  /** Worked out by the rules; not announced yet. */
  forecast: boolean;
}

export interface EventInput {
  id: string | null;
  date: string;
  endDate: string | null;
  repeat: string | null;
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
  holidays: Holiday[];
  events: Occurrence[];
}

/** Mirrors `popups::PopupContent`: what the popup window shows, a day's
 *  holidays and events or a toast in the middle of a window. */
export type PopupContent =
  | ({ kind: "hover" } & TooltipContent)
  | { kind: "toast"; seq: number; text: string };

/** Mirrors `popups::EditorTarget`: a day, and the event in the form (null:
 *  a new one). */
export interface EditorTarget {
  date: string;
  id: string | null;
}

/** Mirrors `snapshot::Changes`: what a merge would do. */
export interface MergeChanges {
  addedEvents: number;
  updatedEvents: number;
  addedNotes: number;
  updatedNotes: number;
}

/** Mirrors `transfer::Found`: what an export file holds. */
export interface FoundImport {
  events: number;
  notes: number;
  eventsHere: number;
  notesHere: number;
  /** Null when there would be too much after merging. */
  merge: MergeChanges | null;
}

export interface NoteView {
  content: string;
  color: string;
}

/** One spelling for each character, however it was typed: the same password
 *  then gives the same key on every device. */
const password = (typed: string) => typed.normalize("NFC");

/** Typed wrappers for the Rust commands (`commands.rs`). */
export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setLocked: (locked: boolean) => invoke<void>("set_locked", { locked }),
  showCalendarMenu: () => invoke<void>("show_calendar_menu"),
  getNote: (id: string) => invoke<NoteView>("get_note", { id }),
  saveNoteContent: (id: string, content: string) => invoke<void>("save_note_content", { id, content }),
  showNoteMenu: (id: string, inLink: boolean) => invoke<void>("show_note_menu", { id, inLink }),
  openLink: (url: string) => invoke<void>("open_link", { url }),
  listEvents: (from: string, to: string) => invoke<Occurrence[]>("list_events", { from, to }),
  /** Public holidays of the countries that are switched on, by date. */
  listHolidays: (from: string, to: string) => invoke<Holiday[]>("list_holidays", { from, to }),
  /** The calendar has loaded, or a new day has begun: on an update day, the
   *  holidays are fetched. */
  dayStarted: () => invoke<void>("day_started"),
  /** Every event once, in the order of the overview. */
  listAllEvents: () => invoke<EventItem[]>("list_all_events"),
  saveEvent: (event: EventInput) => invoke<EventItem>("save_event", { event }),
  deleteEvent: (id: string) => invoke<void>("delete_event", { id }),
  openEditor: (date: string, id: string | null = null) => invoke<void>("open_editor", { date, id }),
  /** What the editor should show, for a page that just loaded. */
  editorTarget: () => invoke<EditorTarget | null>("editor_target"),
  /** The editor now shows this day: it goes in the window's title. */
  editorShows: (date: string) => invoke<void>("editor_shows", { date }),
  showTooltip: (date: string, cell: CellRect) => invoke<void>("show_tooltip", { date, cell }),
  hideTooltip: () => invoke<void>("hide_tooltip"),
  tooltipReady: () => invoke<PopupContent | null>("tooltip_ready"),
  placeTooltip: (seq: number, width: number, height: number) => invoke<void>("place_tooltip", { seq, width, height }),
  /** The toast `seq` has faded out. */
  toastDone: (seq: number) => invoke<void>("toast_done", { seq }),
  /** False if the user went back from choosing a place. */
  exportData: (typed: string) => invoke<boolean>("export_data", { password: password(typed) }),
  /** The name of the file the user chose, or null. */
  chooseImport: () => invoke<string | null>("choose_import"),
  openImport: (typed: string) => invoke<FoundImport>("open_import", { password: password(typed) }),
  runImport: (how: "merge" | "replace") => invoke<void>("run_import", { how }),
  forgetImport: () => invoke<void>("forget_import"),
  /** When the last import was (UTC), if it can be undone. */
  lastImport: () => invoke<string | null>("last_import"),
  undoImport: () => invoke<void>("undo_import"),
};
