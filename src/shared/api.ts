import { invoke } from "@tauri-apps/api/core";

/** Mirrors `model::Settings` on the Rust side. */
export interface Settings {
  locked: boolean;
  calendar: { opacity: number };
  noteOpacity: number;
}

export interface NoteView {
  content: string;
  color: string;
}

/** Typed wrappers for the Rust commands (`commands.rs`). */
export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  setLocked: (locked: boolean) => invoke<void>("set_locked", { locked }),
  getNote: (id: string) => invoke<NoteView>("get_note", { id }),
  saveNoteContent: (id: string, content: string) => invoke<void>("save_note_content", { id, content }),
  showNoteMenu: (id: string) => invoke<void>("show_note_menu", { id }),
};
