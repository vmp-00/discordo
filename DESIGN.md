# DESIGN.md · Discordo

Direction owner: vemprs. Request: "UI similar to Discord".
That direction was explicitly requested, so R-30 (do not imitate popular products) is
overridden with a caveat: structure and tokens are mirrored, Discord assets, logo, font,
and icons are not.

Dial: ENERGY 1 / RHYTHM 1 / MOTION 1.
Why: a chat app is used for hours, so it stays calm (ENERGY 1), the column grid is fixed
so the eye never re-searches for position (RHYTHM 1), and motion only appears on hover or
state change so it does not interrupt conversation (MOTION 1).

Design Read: a desktop chat app for Discord users who already know the three-column
habit, in a Discord-dark visual language, dial ENERGY 1 / RHYTHM 1 / MOTION 1.

## Measured tokens

Taken from Discord web through CDP `getComputedStyle` (2026-12-05), not guessed.

| Token | Value | Source |
|---|---|---|
| Server rail | `#1E1F22` | rail `backgroundColor`, 72px |
| Channel sidebar | `#2B2D31` | 302px panel |
| Channel surface | `#313338` | `main` |
| Brand | `hsl(234.935 85.556% 64.706%)` = `#5865F2` | `--brand-500` |
| Normal text | `#DBDEE1` | `--text-normal`, derived from `neutral-*` |
| Muted text | `hsl(232.5 3.96% 60.392%)` = `#949BA4` | `--text-muted` |
| Link | `hsl(212.795 82.564% 61.765%)` = `#00A8FC` | `--text-link` |
| Online | `hsl(141.649 44.292% 42.941%)` = `#23A55A` | `--status-positive` |
| Danger | `hsl(357.692 67.826% 54.902%)` = `#F23F43` | `--status-danger` |
| Warning | `hsl(39.505 98.058% 59.608%)` = `#F0B232` | `--status-warning` |
| Radius | `8 / 12 / 16px` | `--radius-sm/md/lg` |
| Spacing | `4 / 8 / 12 / 16 / 24px` | `--space-*` |
| Rail width | `72px` | measured rail box |
| Sidebar width | `240px` | measured channel panel |
| Header height | `48px` | `--custom-channel-header-height: 49px` |

Font: system stack (`system-ui, Segoe UI, Roboto, Helvetica Neue, Arial`).
Why: `gg sans` belongs to Discord and cannot be redistributed; the system stack is the
closest metric match and adds no download. Inter is deliberately avoided because it is
the default AI choice, not a choice that reflects a product.

## Themes

Three themes, all required to pass contrast (R-34):
`slate` (default, Discord surfaces), `oled` (pure black for OLED panels),
`nord` (cool blue). No gradient or glassmorphism themes.

## Decision rationale

- Color: Discord neutrals so long-time users immediately know where channels, chat, and members are.
- Layout: a fixed 72/240/flex/240 three-column grid, because it is the only arrangement where
  switching channels and members does not shift the chat content.
- Typography: 14-16px, because Discord is read as dense messages, not big headlines.
- Spacing: a 4px scale, so message rows and channel items share one rhythm.
- Icons: relevant inline glyphs (hash for text channels, speaker for voice, pin, react),
  not sparkles or stars.
- Shadow: only modals and drawers (an elevation cue), never on cards or buttons.
- Motion: 150-300ms `cubic-bezier(0.34, 1.56, 0.64, 1)` only on hover, modal open,
  and new messages; fully disabled under `prefers-reduced-motion`.

## Boundaries

No Discord asset is used: Discord's logo, icons, font, avatars, and copy are not
copied. Server and member data is clearly labelled Guest Demo data.

## Theme override: Obsidian (anti-slop overhaul)

The `slate` theme was replaced by the Obsidian palette on explicit request. The Discord
tokens above stay as a structural reference, not as colors. Live tokens are in
`tailwind.css` (`[data-theme="slate"]`), and every value below comes from there.

| Tier | Role | Value |
|---|---|---|
| 0 | Server rail | `#060608` |
| 1 | Channel and member sidebar | `#0A0B0E`, line `rgba(255,255,255,.06)` |
| 2 | Chat canvas | `#0E1015` + radial glow `rgba(99,102,241,.07)` blur |
| 3 | Cards, inputs, toolbar | `#14171F`, inner highlight `inset 0 1px 0 rgba(255,255,255,.06)` |

Accent `#6366F1`, link `#818CF8`. No mixed slate grays: every surface uses one of the
four tiers above. The `oled` and `nord` themes remain and each get their own `--card` so
tier 3 never falls back to the wrong color.

Frameless desktop window: `with_decorations(false)` + `with_menu(None)`, a hand-built
34px titlebar (`src/components/layout/titlebar.rs`) with drag via `drag_window()`,
minimize/maximize/close through `DesktopService`. Web and Android do not render the
titlebar (`AppTitleBar` is a no-op).
