/**
 * Event categories: name, colour and icon. The ids, in the same order,
 * are also in `EVENT_CATEGORIES` (src-tauri/src/model.rs), which checks
 * what the editor saves; tests/categories.test.ts keeps the two lists equal.
 *
 * The order is the editor's, and the calendar's: a day with several
 * categories shows the first one in this order.
 *
 * Each icon is a round badge in the category's colour with a white
 * drawing on a 24 × 24 grid, drawn for DeskPebble (no image files, no
 * network). Shapes are bold, so they still read at about 10 px.
 */

export interface Category {
  id: string;
  /** Shown in the editor. */
  name: string;
  color: string;
  /** The white drawing; `bg` is the badge colour, for cut-out details. */
  glyph: (bg: string) => string;
}

/** Attributes of a white line drawing. */
const LINE = 'fill="none" stroke="#fff" stroke-linecap="round" stroke-linejoin="round"';

export const CATEGORIES: readonly Category[] = [
  {
    id: "important",
    name: "重要",
    color: "#e5484d",
    glyph: () => '<rect x="10.3" y="4.6" width="3.4" height="10" rx="1.7"/><circle cx="12" cy="18.2" r="1.9"/>',
  },
  {
    id: "holiday",
    name: "假日",
    color: "#f08c2a",
    glyph: () =>
      '<circle cx="12" cy="12" r="3.6"/>' +
      `<path ${LINE} stroke-width="1.9" d="M12 4.2v2.2M12 17.6v2.2M4.2 12h2.2M17.6 12h2.2M6.5 6.5 8 8M16 16l1.5 1.5M6.5 17.5 8 16M16 8l1.5-1.5"/>`,
  },
  {
    id: "travel",
    name: "旅行",
    color: "#1ea7c5",
    // A plane flying up and to the right.
    glyph: () =>
      '<g transform="rotate(45 12 12)">' +
      '<rect x="10.9" y="3.8" width="2.2" height="15.5" rx="1.1"/>' +
      '<path d="M12 9.2l7.6 4.4v1.6L12 12.8l-7.6 2.4v-1.6z"/>' +
      '<path d="M12 16.4l3.4 2.4V20L12 19l-3.4 1v-1.2z"/>' +
      "</g>",
  },
  {
    id: "fun",
    name: "遊玩",
    color: "#7ab32e",
    // An ice cream cone.
    glyph: (bg) =>
      '<circle cx="12" cy="9.4" r="4.3"/><path d="M8.1 12.4h7.8L12 20.4z"/>' +
      `<path d="M7.4 12.9h9.2" stroke="${bg}" stroke-width="1"/>`,
  },
  {
    id: "party",
    name: "派對",
    color: "#9b5de5",
    // A balloon on a string.
    glyph: (bg) =>
      '<ellipse cx="12" cy="9.6" rx="4.6" ry="5.4"/><path d="M12 14.6l1.2 1.7h-2.4z"/>' +
      `<path ${LINE} stroke-width="1.2" d="M12 16.3c-1.3 1.2 1.2 2.2 0 3.6"/>` +
      `<ellipse cx="10.2" cy="7.6" rx="1" ry="1.6" fill="${bg}" transform="rotate(30 10.2 7.6)"/>`,
  },
  {
    id: "medical",
    name: "醫療",
    color: "#2fa866",
    glyph: () =>
      '<path stroke="#fff" stroke-width="1" stroke-linejoin="round" d="M10.1 5.6h3.8v4.5h4.5v3.8h-4.5v4.5h-3.8v-4.5H5.6v-3.8h4.5z"/>',
  },
  {
    id: "business",
    name: "商務",
    color: "#3b78d8",
    // A briefcase.
    glyph: (bg) =>
      `<path ${LINE} stroke-width="1.7" d="M9.4 8.6V7.2c0-.8.6-1.4 1.4-1.4h2.4c.8 0 1.4.6 1.4 1.4v1.4"/>` +
      '<rect x="5" y="8.4" width="14" height="10" rx="2"/>' +
      `<path d="M5 12.8h14" stroke="${bg}" stroke-width="1"/><rect x="10.8" y="11.6" width="2.4" height="2.4" rx=".6"/>`,
  },
  {
    id: "work",
    name: "工作",
    color: "#5a5fc8",
    // A laptop.
    glyph: (bg) =>
      '<rect x="6.6" y="6.2" width="10.8" height="8" rx="1.2"/>' +
      `<rect x="8.1" y="7.7" width="7.8" height="5" rx=".4" fill="${bg}"/>` +
      '<path d="M4.6 15.4h14.8l-1.2 2.4c-.2.3-.5.5-.9.5H6.7c-.4 0-.7-.2-.9-.5z"/>',
  },
  {
    id: "todo",
    name: "待辦",
    color: "#d39d12",
    glyph: () => `<path ${LINE} stroke-width="2.6" d="M7 12.4l3.4 3.4 6.8-7.2"/>`,
  },
  {
    id: "shopping",
    name: "購物",
    color: "#e0559a",
    // A shopping bag.
    glyph: (bg) =>
      '<path d="M6.4 9h11.2l-.8 9.6c0 .5-.5.9-1 .9H8.2c-.5 0-1-.4-1-.9z"/>' +
      `<path ${LINE} stroke-width="1.6" d="M9.4 11V8.4a2.6 2.6 0 0 1 5.2 0V11"/>` +
      `<circle cx="9.4" cy="11.2" r=".9" fill="${bg}"/><circle cx="14.6" cy="11.2" r=".9" fill="${bg}"/>`,
  },
  {
    id: "personal",
    name: "個人",
    color: "#a7744c",
    glyph: () => '<circle cx="12" cy="8.6" r="3.3"/><path d="M5.8 18.6a6.2 5.4 0 0 1 12.4 0z"/>',
  },
];

const BY_ID = new Map(CATEGORIES.map((c, i) => [c.id, { category: c, rank: i }]));

/** The category with this id; none for no category or an unknown id. */
export function findCategory(id: string | null | undefined): Category | undefined {
  return id ? BY_ID.get(id)?.category : undefined;
}

/** The categories of a day's events, each once, in the order of
 *  `CATEGORIES`. Events with no (or an unknown) category are left out. */
export function dayCategories(events: readonly { category: string | null }[]): Category[] {
  const ranks = new Set<number>();
  for (const e of events) {
    const found = e.category ? BY_ID.get(e.category) : undefined;
    if (found) ranks.add(found.rank);
  }
  return [...ranks].sort((a, b) => a - b).map((r) => CATEGORIES[r]);
}

/** A category's badge as SVG markup. It holds only our own drawing and
 *  colours, so it is safe to put in `innerHTML`. */
export function badge(category: Category, className = "badge"): string {
  return (
    `<svg class="${className}" viewBox="0 0 24 24" aria-hidden="true" focusable="false">` +
    `<circle cx="12" cy="12" r="12" fill="${category.color}"/>` +
    `<g fill="#fff">${category.glyph(category.color)}</g></svg>`
  );
}
