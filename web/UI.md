# Drift UI rules

The interface is one graphite surface with a few raised layers. These rules keep
new screens from drifting into a different visual language.

## 1. Surfaces, not strokes

- Controls, fields, cards, menus, popovers and sheets have **no border**.
  They are defined by their fill.
- Two elevations only:
  - **Docked** (chrome, tabs, settings rows, search fields): fill from
    `--frame`, `--control` or `--raised`.
  - **Floating** (menus, downloads, settings sheet, toasts): fill + one soft
    shadow. No outline.
- A hairline (`1px var(--line-soft)`) is allowed only **between stacked rows**
  inside a list. Never as a frame around a group, card or panel.
- Selection is shown with fill and text colour, not with an outline.
- Exceptions that may keep a ring: keyboard focus (`:focus-visible`), radio and
  checkbox indicators, and the split-view resize handle. These communicate
  state, not decoration.

## 2. Tokens

| Token | Value | Use |
| --- | --- | --- |
| `--canvas` | `#17191b` | page / settings body |
| `--frame` | `#202225` | window chrome, docked panels |
| `--control` | `#282a2e` | inputs, quiet buttons |
| `--raised` | `#34373b` | hover, active tab, selected row |
| `--hover` | `#292c30` | hover on quiet rows |
| `--panel` | `#222427` | floating menu fill |
| `--line-soft` | `#303236` | row divider only |
| `--ink` | `#eff0f2` | primary text |
| `--quiet` | `#aaafb6` | secondary text and icons |

- Accent: `--accent` (ice `#91b5cf`, sage `#9aaf92`, sand `#c3a77e`). Accent is
  used for focus, links, progress and the active tab mark — not for large fills.
- Radii: `8px` controls, `10px` menus, `12px` sheets, `14px` modals.
- Motion: `130ms ease-out` for colour, `210ms cubic-bezier(.2,.8,.2,1)` for panels.
- Danger / close: `#a62e39` on hover only.

## 3. Icons

- Every icon comes from `Icon.svelte` with path data in `icons.ts`. Do not paste
  SVG into components and do not use text glyphs (`×`, `+`, `−`) as icons.
- One grid: `24 × 24`, `1.6px` stroke, round caps and joins, stroke only,
  `currentColor`, no fills.
- Four sizes only: `12` micro marks, `14` dense chrome, `16` default, `20`
  feature marks.
- Icons are always `aria-hidden`. The control carries `aria-label` and a
  tooltip.
- The icon inherits colour from the control; state changes use the control's
  `color`, not a second icon asset.

## 4. Tooltips

- Use the `tooltip` action: `use:tooltip={'Label'}`.
- Never use the native `title` attribute. Native bubbles do not match the app.
- Tooltip labels are short verb phrases (`Close tab`, `New tab (Ctrl+T)`).

## 5. States

- Hover: step one fill up (`--hover` → `--raised`).
- Active / selected: `--raised` fill plus `--ink` text.
- Focus: one ring, `2px #7d9db8` with `1px` offset; inside dense chrome use a
  `1px` inner ring instead.
- Disabled: `opacity: .35`, no hover fill.
- No decorative press scaling; movement is reserved for panel entrance.
