# Phase 12, Sub-phase 7: the UI/UX review

**Reviewer:** Subagent 5, the `ui-ux-designer` agent, owner of the settings app's design (plan D7). It has no shell: it read the code, the design, eight screenshots of the real app and Omarchy's theme files, computed every contrast by hand from WCAG's formula, and wrote the design's changes. **The implementer** (the second half of Sub-phase 7) builds, tests and commits them, and completes sections 8, 9 and 11.
**Reviewed:** branch `phase-12-deep-review` at `646d889` (after Sub-phase 6), on 2026-11-26.
**Scope added by the owner the same day:** OpenDeepCool's own light and dark themes first and in full; then every Omarchy stock theme; the layout of every page and state; a coverage table; a weston screenshot test wherever a picture is missing; every defect fixed in this sub-phase unless it contradicts an owner decision.
**Revised on 2026-12-01** after the owner's rule (plan D12): "when using the system theme, it should follow the system theme, colours, transparency, opacity, etc. But when using its own app theme, then the designer agent can choose what fits best for dark and light themes in terms of how much to put in each property." What changed: **D56 is withdrawn** before it was built; UIX-01 to UIX-03 and UIX-16 become findings the rule leaves unchanged, their figures kept as measured; **Q-UIX-1 and Q-UIX-3 are answered**; D57, D58 and D64 are revised; two decisions are new, **D65** (the rule, with the check of every earlier decision) and **D66** (three of Omarchy's values the app didn't follow); three findings are new (UIX-19 to UIX-21) and one question (Q-UIX-4); the own themes keep every value. Omarchy's theme files and GTK's documentation were read again on 2026-12-01. **The owner answered the same day** (plan D13): Q-UIX-4, option (a), is **D67** (a chosen tile and toggle under an Omarchy theme as Omarchy draws each kind); Q-UIX-2, yes, is **D68** (a title on the text of the button group or dropdown beside it); and the rule covers colours, transparency and opacity, not the theme's font or spacing. No question is left open.
**Revised again on 2026-12-02,** after the build and its tests (sections 8, 9 and 11): **D69** is new, the focus ring on the focused control alone (UIX-22, which the implementer's pictures found: a ring around every box that holds the focused control); and the texts are brought in line with what was built and verified: D58's list-view rule, D67's border checks and S-10's parenthetical, D68's page growth (11 px, intended), and section 10's unverified points.
**Revised on 2026-12-02 for Sub-phase 8's findings** (the code review, `docs/prp/deep-review/code-review.md`, sent through the orchestrator under plan D10), after reading Omarchy's packaged shell the same day: **D67 is revised** (CRV-05: the chosen tile's frame is 3 px, the picture picker's own width; the picker's missing keys take Omarchy's own defaults); **D70 is new** (CRV-04: a given `pressed-color`, Omarchy's fallbacks for a missing `[popups]` or `[tooltip]` border and width, the tooltip's width, and a hover or focus width of 0, the widths sorted under D13); two findings are new (UIX-23, UIX-24) and one question (Q-UIX-5, decisions log D32's other `[controls]` fallbacks); section 10's unverified points take the code review's evidence. The colour forms Omarchy accepts and the app doesn't stay the owner's question Q-CRV-1, as the orchestrator directed. **Corrected the same day at the orchestrator's check:** a missing `pressed-color` keeps decisions log D32's `normal-color` until the owner answers Q-UIX-5, which now asks about it too; D12 decides only a `pressed-color` the theme gives.
**Revised on 2026-12-07 for Sub-phase 9** (the cross-phase integration), by the designer who took Subagent 5's place, after the owner's answers of 2026-12-04 (plan D14, "all as recommended") and a new reading of Omarchy's packaged shell and theme scripts: **Q-UIX-5 is answered** (D73: a theme's missing `[controls]` keys fall back as Omarchy's shell does, replacing decisions log D32 under an Omarchy theme), and so is the code review's **Q-CRV-1** (D71 and D72: every colour form and reference Omarchy's shell takes in `shell.toml`, the file read line by line as Omarchy reads it); **D74** adds S-15's third picture and confirms its checks; **D75** words a refusal by logind's view of the session, now that a polkit with no answer refuses (the architecture follow-up's change, `a3b489a`). Two findings are new (UIX-25, UIX-26) and one question (Q-UIX-6: three differences from Omarchy's shell that owner decisions keep). Sections 8, 9 and 11 are the implementer's.
**Revised on 2026-12-15 for Sub-phase 9's second UI/UX follow-up**, by the designer who took the place of the designer of 2026-12-07 (which can't be resumed), after the owner's answer to **Q-UIX-6** (the tracking file's Q15; plan D15, 2026-12-15: each part as recommended) and a new reading of Omarchy's packaged shell and stock themes, both updated by Omarchy since 2026-12-07 (every shell function the app follows reads as before; the stock themes changed, below; section 10): **D76** (a colour's own alpha replaced in a fill, a background and the picker's frames, multiplied in a border, as Omarchy's shell does; it replaces Phase 10's decisions log D39 there), **D77** (an alpha read as Omarchy reads it, quoted or bare, clamped to 0 to 1 with a line; P10-05 widened again), **D78** (the user's own `~/.config/omarchy/shell.toml`, merged over the theme's and watched, only while the Omarchy theme is followed: a change of scope the owner approved), **D79** (the three theme files read without blocking and within 1 MiB, each refusal named: UIX-27, new) and **D80** (the stock themes, the pictures and the mockups: none changes). The stock themes are corrected: still 24, osaka-jade gone and anduril-bluechip new, every one with a `colors.toml`, so no stock theme takes the "no `colors.toml`" path any more (sections 2, 9 and 10, Appendices A2 and B). Sections 8, 9 and 11 are the implementer's; each has a dated note naming what it adds.

## 1. Executive summary

The settings app is well built for its brief: one window, two pages, every mode one click away, a clear disabled look, keyboard operation throughout, fixed accessible names, motion that stops off screen and under reduced motion. **OpenDeepCool's own themes, Dusk and Snowday, meet WCAG 2.2's contrast needs everywhere but in one place**, the scale marks, which GTK draws at 55 per cent of the text colour (3.9:1 and 3.1:1; in Snowday that is exactly the disabled colour).

**Omarchy's themes are shown as they give their values** (the owner's rule of 2026-12-01). The app maps Omarchy's `muted` key to its hint colour, and Omarchy uses `muted` for comments, borders and placeholders: in **all 23 stock themes that have colours, every hint, note and reason line is under 4.5:1 on a card (1.3 to 4.3:1)**, and in 19 of them fainter than the disabled text; the warning text is under 4.5:1 in 7 themes, and the accent under 3:1 in 4. (On 2026-12-15 the stock themes are 24, every one with colours: osaka-jade, which had none, is gone, and anduril-bluechip, new, has its hints at 2.1:1 on the card and fainter than its disabled text, its warning text and accent above those bars; so all 24, and 20 of them, Appendix B.) The first version of this review decided to lift those colours (D56); the owner's rule withdraws that before it was built: under a system theme these are the theme's own contrast. What the rule does change: under an Omarchy theme a tooltip and the open GPU list take the theme's own `[tooltip]` and `[popups]` (D58, revised), an inactive see-through window Omarchy's 0.96 (D66), and, by the owner's answer, a chosen mode tile is framed as Omarchy's picture picker frames a picture and a chosen toggle filled without a border, as Omarchy's controls are (D67).

Smaller defects, unchanged by the rule: the scale's filled bar is GTK's blue in every theme (D57); tooltips, the GPU list's rows and the scrollbars keep GTK's built-in colours, so a theme switch can leave them in the wrong variant (D58); linked toggles have rounded inner corners (D59); "Refreshed", the cooler banners and the lost-reading line reach no screen reader (D60); two names and a description the design promised are missing (D61); three texts can widen their control (D62); a dead stylesheet rule and about twenty stale passages in the design (D63); and no screenshot shows the header, Snowday's off screen, the not-available message, a banner, the Startup card, the GPU list, a focus ring or an Omarchy-like theme (D64). The pictures D64 added then showed one more defect: with keyboard focus shown, the accent ring is drawn around every box that holds the focused control as well as around the control (D69).

**27 findings:** none High, 5 Medium, 16 Low, 6 for information (four of them, UIX-01 to UIX-03 and UIX-16, a theme's own contrast under the owner's rule). The first version counted 17; there were 18. Twenty-four design decisions, **D57 to D80**, are written into `docs/design/settings-app.md`; D56 stays in its log as withdrawn. **The first five questions for the owner are answered** (section 10): Q-UIX-1 and Q-UIX-3 by the rule (D65), Q-UIX-2 as D68 (row titles on the control's text beside button groups and the dropdown), Q-UIX-4 as D67 (the chosen state under an Omarchy theme as Omarchy draws each kind) and Q-UIX-5, with the code review's Q-CRV-1, on 2026-12-04 (plan D14): a theme's own `shell.toml` is read as Omarchy's shell reads it, its forms, references and fallbacks included (D71 to D73). **The sixth, Q-UIX-6** (2026-12-07, low priority: three places where a theme's own `shell.toml` was still drawn differently from Omarchy's shell, each kept by an owner's decision: a colour's own alpha, an alpha outside 0 to 1 or in quotes, and the user's own `shell.toml`), **was answered on 2026-12-15** (plan D15, each as recommended): the app follows Omarchy's shell in all three (D76 to D78), and reads the three theme files by one bounded rule (D79, UIX-27). No question is open. Since a polkit that doesn't answer refuses (2026-12-04), the app also words a refusal by logind's view of its session, so the user at the PC is no longer told the session is remote (UIX-26, D75).

## 2. Review scope

- **Read:** the guideline, the Phase 12 plan and tracking file, `AGENTS.md`, `docs/spec/settings.md`, the design (`docs/design/settings-app.md`, searched by section; `palette-winter.md`; the design README), the mockups' sources (`mockups-src/app.css`, searched `app.js`), the app's UI code (`crates/odc-app/src/ui/*`, `theme.rs`, `theme_choice.rs`, `app.css`, `window/follow.rs`, `model.rs`, `boot.rs` in part) and the AT-SPI scenarios' helpers (`crates/odc-ui-e2e/src/scenarios/`).
- **Screenshots** (the weston tests at `646d889`): `display-page.png`, `configuration-page.png`, `configuration-startup.png`, `off-screen.png`, `light-display.png`, `light-configuration.png`, `disabled-dark.png`, `disabled-light.png`.
- **Themes:** Dusk and Snowday from `theme.rs`; Omarchy's 24 stock theme folders, of which 23 have a `colors.toml` and one (`osaka-jade`) holds only an intro video (on 2026-12-15 still 24 folders, every one with a `colors.toml`: osaka-jade is gone and anduril-bluechip is new, Appendix B); and Omarchy's `shell.toml` template, which every stock theme uses (none ships its own): normal fill 0.04, normal border 0.40, hover 0.08 and 0.25, focus as hover, selected fill 0.18, pressed 0.22.
- **Contrast:** WCAG 2's relative luminance and ratio, by hand, channel by channel, to about four significant digits, for 16 pairs in each of the 25 themes (Appendix B). Two own-theme figures of the design's table were recomputed to check the method: all agree with the design's.
- **Read again on 2026-12-01, for the revision:** the whole `shell.toml` template (its `[tooltip]`, `[popups]`, `[menu]`, `[image-picker]` and `[hyprland]` sections, not only `[controls]`), `omarchy-theme-set-templates` (`shell_gradient`), `default/hypr/helpers.lua`, `toggles/window-glassy.lua`, `workspace-modes.lua`, the stock themes' `hyprland.lua` files and `colors.toml` keys; `theme.rs`, `window_style.rs`, `app.css` and the theme tests; GTK's and libadwaita's documentation on `:backdrop`, custom properties and `:root`.
- **Read on 2026-12-07, for Sub-phase 9** (by the designer who took Subagent 5's place, which can't be resumed): the plan's D7 and D10 to D14, the tracking file's Sub-phase 9 section with Q11 and Q13, the code review's CRV-04 and Appendix A, Phase 10's decisions log (D32, D39) and solution review (P10-05); Omarchy's packaged shell and theme scripts again (section 12); `theme.rs`, the refusal's path through the app and the service, and the AT-SPI scenarios it touches.
- **Read on 2026-12-15 and 2026-12-16, for Sub-phase 9's second follow-up** (by the designer who took the 2026-12-07 designer's place): the plan's D7 and D10 to D15, the tracking file's Sub-phase 9 section with Q15 and its leads on the stock themes, Phase 10's decisions log (D39) and solution review (P10-05); Omarchy's packaged shell again, its stock themes, and Omarchy's repository's themes folder (section 12); `theme.rs` and its tests, `ui/omarchy.rs`, `ui/window/follow.rs`, `flags.rs`, `main.rs`, the theme window tests and their fixtures; JavaScript's `Number`, fifo(7) and open(2).
- **Not done:** running the app, pressing keys, measuring pixels (no shell). What only a render can show is marked **unverified** and has a screenshot test in D64.
- **Earlier specialists:** no UI finding was deferred to this sub-phase. Their leads for UI/UX were read: the live tiles' strips come from the renderer alone (`822402a`, no visible change), `ThemeCard`'s four flags (CLN-14) left as they are, and RST-04's lints apply to any code this sub-phase adds.

## 3. Current implementation assessment

**Strengths.** The structure is the simplest that reaches every mode and setting (D1, D2, D5). Every control is reachable from the keyboard, the pointer takes no focus (D48), focus has a 2 px accent ring (drawn, until D69, on every box around the focused control too), insensitive controls leave the Tab order, and focus moves sensibly between pages. Names are fixed, reasons are descriptions, the page change, refusals, Start at boot and the not-available state are announced. Motion is content only, stops off screen, minimised or suspended, and honours both of GTK's motion settings. The disabled look (D55) is one rule. The window sizes itself to its content and scrolls where the monitor is short. The type scale has five sizes in em and two weights; spacing follows one rhythm (2, 4, 6, 8, 10, 14, 18, 24).

**How the theme is chosen** (`theme_choice.rs`, its 48-case test, and the design's table): with "Use system theme" on, an Omarchy theme wins; without one, GTK's preference gives Snowday for light and **Dusk for dark and for no preference**; with no Omarchy theme and no portal at all ("no system theme found"), the switch is insensitive with a warning and the service's `DarkTheme` decides (dark by default). With the switch off, `DarkTheme` decides. Verified in the code; matches the design.

**Switching themes while running** (`window/follow.rs`, `set_theme`): one CSS provider is reloaded, the window's classes (`glassy`, `own-corners`, `own-light`) follow, and the preview and every tile are recoloured and redrawn. Everything the app's stylesheet colours changes at once. **What doesn't:** the parts GTK's built-in theme draws and the stylesheet doesn't cover (tooltips, the open list's rows, scrollbars, the scale's marks, bar and trough ring), which follow the desktop's preference instead (UIX-04 to UIX-07; D57, D58).

**The own themes** pass every row of the design's contrast table (verified by recomputation: text 11.0 and 8.6 to 11.0, hints 5.3 to 6.5, accent 5.0 to 6.4, warnings 5.0 to 6.9, pressed gear 4.0, dots 6.5 to 8.9) and every pair outside it but the scale marks (Appendix B).

**The Omarchy themes** are shown as they give their values (the owner's rule, D65): the app takes `muted`, `yellow` and `accent` at face value, where Omarchy's own templates use `muted` for comments, borders and placeholders, so each theme's own contrast is what the app shows. Appendix B has every figure.

**Every decision against the owner's rule of 2026-12-01** (the full table, with the reasons, is in the design: Answers decided on 2026-12-01):

| Decision or rule | Under the owner's rule |
|---|---|
| D56, the contrast floors | **Withdrawn** before it was built |
| The `colors.toml` tokens; `[controls]` as given | Hold |
| D55, `--disabled` (the theme has no disabled colour) | Holds; its order, below |
| D57, the scales (marks `--muted`, bar `--accent`, one ring) | Holds: the theme gives the scales nothing, and `muted` is its own colour for dim text |
| D58, GTK's own parts | **Revised:** a tooltip and the open list's card take the theme's `[tooltip]` and `[popups]` |
| D59 to D63 | Hold: no colour, alpha or opacity (Omarchy's radii are 0) |
| D64, the screenshots | **Revised:** S-8, S-10 and S-11 assert each key as given; S-14 is new |
| The window's opacity: Opaque 1, Glassy 0.75 | Hold: one value for both window states |
| Transparent 0.985 | **Corrected:** 0.96 while the window is inactive, as Omarchy's (D66) |
| What carries the window's alpha; the preview's frame and the notice opaque; the corners untouched | Hold: the owner's rules of 2026-11-22, and no value given for the frame or the notice |
| A `colors.toml` colour's own alpha dropped (decisions log D39) | Holds: no stock theme gives one on a key the app reads (the same on 2026-12-15). A `shell.toml` colour's own alpha, which D39 multiplied everywhere, is since 2026-12-15 replaced in a fill, a background and the picker's frames and multiplied in a border, as Omarchy's shell does (D76, the owner's answer to Q-UIX-6) |
| A missing key takes the own theme's value (P10-05, decisions log D32) | Holds for `colors.toml`: no value given, and every stock theme gives every key. For `shell.toml`, since 2026-12-02 the app shows a given `pressed-color` (D70) and falls back as Omarchy's shell does for `[popups]`, `[tooltip]` (D70) and `[image-picker]` (D67 revised); D32's `[controls]` fallbacks, a missing `pressed-color` among them, stand and are the owner's question Q-UIX-5. **Since 2026-12-07** (the owner's answers of 2026-12-04, plan D14): Omarchy's own `[controls]` fallbacks (D73), and every colour form and reference Omarchy's shell takes (D71, D72) |
| A missing `selection` at 0.25 | **Corrected** to Omarchy's 0.35 (D66); nothing visible |
| The chosen tile and toggle framed in `--accent` | **Revised** by the owner's answer to Q-UIX-4 (D67): a tile as Omarchy's picture picker frames a chosen picture, a toggle as its controls show a chosen state |
| The focus ring, an accent outline | Holds: an outline is a part the theme's focus state doesn't have; since D69 it is drawn on the focused control alone, still in the theme's accent |
| `shell.toml` `[font]` and `[spacing]` not read | Holds: the owner confirmed on 2026-12-01 that the rule covers colours, transparency and opacity, not font or spacing (plan D13) |
| A floating workspace's opacity override | Not followed: only the compositor knows the workspace (rule 14) |

**D55's order** (disabled text weaker than a hint) holds in the own themes and in 4 of the 23 stock themes (ethereal, starship, vantablack, jade-horse), and is reversed in the other 19 by the theme's own `muted` (on 2026-12-15, 4 of 24 and the other 20: anduril-bluechip, new, reverses it; Appendix B). **Nothing changes:** a `--disabled` under a faint `muted` would be unreadable, and one equal to it would bring back the hint-coloured look the owner couldn't see (D55). The disabled look keeps three signals that don't depend on the hint (the hairline border, no accent, no selected fill), and its text stays weaker than the live text in every theme. The three code comments that claimed the order for every theme are corrected (D65).

**The own themes: no value changes.** Their colours meet WCAG 2.2 everywhere but the marks, which D57 fixes with a token; Transparent stays 0.985 (the most see-through value that keeps every pair at WCAG's minimum over any backdrop is about 0.94 in Dusk and 0.96 in Snowday, so a visible Transparent would give up readability, which is Glassy's part); Glassy stays 0.75.

## 4. Identified issues and weaknesses

1. Hint text, warning text and the accent under WCAG's minimum in many stock Omarchy themes: each theme's own contrast, kept by the owner's rule (UIX-01 to UIX-03).
2. The scales: marks under 4.5:1 in both own themes, the filled bar in GTK's blue, GTK's own focus ring on the trough (UIX-04 to UIX-06).
3. GTK's own parts not themed: tooltips, the GPU list's rows, scrollbars (UIX-07).
4. Linked toggles drawn as separate rounded boxes (UIX-08).
5. Three status messages silent for screen readers (UIX-09).
6. Two group names and one description missing (UIX-10).
7. Three texts that can widen their control or column (UIX-11).
8. A dead stylesheet rule and stale design text (UIX-12, UIX-13).
9. Screenshot coverage gaps, two of them misleading pictures (UIX-14).
10. Row titles above the text of the buttons beside them (UIX-15; answered by the owner: D68).
11. A chosen toggle's label at 4.35 and 4.38:1 in two Omarchy themes, set by `shell.toml`'s alpha: the theme's own (UIX-16).
12. Tooltips and the open list don't take the theme's own `[tooltip]` and `[popups]` (UIX-19).
13. Two of Omarchy's values not followed: the inactive window's 0.96 and the `selection` fallback's 0.35 (UIX-20).
14. The accent frame of a chosen tile or toggle replaces the theme's own chosen border (UIX-21; answered by the owner: D67).
15. The focus ring drawn around every box that holds the focused control, as well as around the control (UIX-22: D69).
16. The chosen tile's frame 2 px where Omarchy's picture picker draws 3 px (UIX-23, the code review's CRV-05: D67 revised).
17. Keys Omarchy's shell reads and the app doesn't, and fallbacks that differ from the shell's (UIX-24, the code review's CRV-04: D70, D67 revised, and the question Q-UIX-5, answered on 2026-12-04: D73).
18. Colour forms and references Omarchy's shell takes in `shell.toml` and the app refused, and a file one line of which Omarchy reads and TOML doesn't losing every value (UIX-25, the code review's CRV-04 and Q-CRV-1, answered on 2026-12-04: D71, D72).
19. A refusal worded as a remote session's for the user at the PC, now that a polkit with no answer refuses too (UIX-26: D75).
20. The theme's files read whole, so a FIFO in a file's place freezes the window and a huge one is held in memory, and an unreadable file taken as missing without a word (UIX-27: D79, found while specifying the owner's answer to Q-UIX-6 (c), which adds a third file).

## 5. Findings by severity

| ID | Severity | Finding | Decision |
|---|---|---|---|
| UIX-01 | Info | `--muted` under Omarchy: 1.3–4.3:1 on the card in all 23 stock themes (WCAG 1.4.3 asks 4.5), fainter than the disabled colour in 19 (on 2026-12-15: all 24, and 20, with anduril-bluechip at 2.1:1): each theme's own contrast | None: the owner's rule (D65); D56 withdrawn |
| UIX-02 | Info | Warning text (`--yellow`) 1.9–4.45:1 in 7 stock themes: the theme's own | None (D65) |
| UIX-03 | Info | Accent under 3:1 on the card in 2 themes, on the pressed gear's fill in 3 (WCAG 1.4.11, 2.4.7): the theme's own | None (D65) |
| UIX-04 | Medium | Scale marks at GTK's 55 %: 3.9:1 (Dusk), 3.1:1 (Snowday, = `--disabled`), 2.4–4.5:1 in 19 Omarchy themes (20 of 24 on 2026-12-15, anduril-bluechip at 4.4) | D57 |
| UIX-05 | Medium | The scales' filled bar is GTK's selection blue in every theme | D57 |
| UIX-06 | Low | GTK's own focus ring on a focused scale's trough (unverified by pixels) | D57 |
| UIX-07 | Medium | Tooltips, the GPU list's rows and scrollbars in GTK's built-in variant colours | D58 |
| UIX-08 | Low | Linked toggles round all four corners of every button | D59 |
| UIX-09 | Medium | "Refreshed", the cooler banners and the lost-reading line are not announced (WCAG 4.1.3) | D60 |
| UIX-10 | Low | No group name for Rotation and Temperature unit; no description on the insensitive Use system theme switch | D61 |
| UIX-11 | Low | Group reason lines, the feedback notice and the GPU button label can widen their column or control | D62 |
| UIX-12 | Low | Dead rule `dropdown.warn > button` | D63 |
| UIX-13 | Low | About twenty passages of the design misdescribe the app | D63 |
| UIX-14 | Low | Missing and misleading screenshots | D64 |
| UIX-15 | Low | Row titles sit about 8 px above the text of button groups and the dropdown | D68 (the owner's answer to Q-UIX-2) |
| UIX-16 | Info | Chosen toggle's label 4.35 and 4.38:1 in two stock themes, set by `shell.toml`'s selected-fill alpha: the theme's own | None: Q-UIX-1 answered by D65 |
| UIX-17 | Info | Under Omarchy, control borders (alpha 0.40) are under the design's own 3:1 bar in 19 themes (20 of 24 on 2026-12-15, anduril-bluechip at 2.9 and 2.95) and hover weakens them (0.25); WCAG 1.4.11 asks no boundary of a control its text identifies, and `shell.toml`'s alphas are the owner's rule | None |
| UIX-18 | Info | WCAG 2.2.2 stays unmet by the owner's decision D5 (no pause control); WCAG 2.3.1 estimated below the general flash threshold | None (design text, D63) |
| UIX-19 | Low | Under Omarchy, a tooltip and the open GPU list's card don't take the theme's `[tooltip]` and `[popups]` | D58 (revised), D66 |
| UIX-20 | Low | Two of Omarchy's values not followed: Transparent's 0.96 while the window is inactive; a missing `selection` at the own theme's 0.25, not Omarchy's 0.35 | D66 |
| UIX-21 | Low | Under Omarchy a chosen tile or toggle is framed in the accent, replacing the theme's own chosen border (`selected-border`, width 0) | D67 (the owner's answer to Q-UIX-4) |
| UIX-22 | Medium | With keyboard focus shown, the 2 px accent ring is drawn around every box that holds the focused control (the page's scrolled area, the row of groups, the group or card, the row), not only around the control | D69 |
| UIX-23 | Low | Under an Omarchy theme the chosen tile's frame is 2 px; Omarchy's picture picker strokes a chosen picture 3 px wide (the code review's CRV-05) | D67, revised |
| UIX-24 | Low | Keys Omarchy's shell reads and the app doesn't (`pressed-color`, the hover and focus border widths, the tooltip's border width), and fallbacks that differ from the shell's (a missing `[image-picker]` border, a `[popups]` or `[tooltip]` border or width), for a theme that ships its own `shell.toml` (the code review's CRV-04) | D70, D67 revised; Q-UIX-5, answered 2026-12-04 (plan D14): D73; the user's own `shell.toml`, Q-UIX-6 (c), answered 2026-12-15 (plan D15): D78 |
| UIX-25 | Low | Colour forms and references Omarchy's shell takes in `shell.toml` and the app refused (palette roles, `transparent`, `section.key` references in chains, `#RGB`, decimal `rgb()` and `rgba()`, `0xAARRGGBB`), and `shell.toml` read as TOML, so one line Omarchy's shell reads and TOML refuses (a bare role, a bare width list) costs a theme every value (the code review's CRV-04) | D71, D72 (Q-CRV-1, answered 2026-12-04, plan D14); a colour's own alpha and the alphas' forms, Q-UIX-6 (a) and (b), answered 2026-12-15 (plan D15): D76, D77 |
| UIX-26 | Low | Since a polkit with no answer within 5 s refuses (2026-12-04), the user at the PC can be refused; the app then says "This session is remote or not the active one.", or that the session "may not change settings", and points nowhere | D75 |
| UIX-27 | Low | The theme's `colors.toml` and `shell.toml` are read whole with `fs::read_to_string`, on the window's main loop: a FIFO in a file's place freezes the window, a huge file is held in memory, and a file that can't be read is taken as missing with no line saying why (2026-12-15; the user's own `shell.toml`, D78, adds a third file, outside the theme's folder and often a link) | D79 |

### UIX-01 (Info): hint text under every stock Omarchy theme

- **Evidence:** `theme.rs:284` takes `colors.toml` `muted` as `--muted`; `app.css:51–54` and the UI give it to every hint (`config_page.rs:235`), note, reason line (`display_page.rs:327`, the off screen's text, the not-available text, the GPU in use line, the Theme line, the dropdown's notes) and to the hollow status dot. Appendix B: on the card 1.32 (matte-black) to 4.27 (starship), on the ground 1.48 to 5.22. Omarchy's own templates use `muted` for comments, borders, placeholders and line numbers.
- **Effect:** the reason a mode is disabled ("GPU load: no device found"), the GPU in use, the off screen's explanation and, after D57, the scale marks are hard to read for many people under most stock themes, as the theme's own `muted` makes them. Three comments in the code say the disabled colour is weaker than any theme's `muted` (`app.css:56–58`, `theme.rs:605–608`, `theme/tests.rs:686–688`), which is false in 19 of the 23 themes (in 20 of the 24 on 2026-12-15, Appendix B; D65 corrected the comments).
- **Decision:** none, by the owner's rule of 2026-12-01 (D65; plan D12): a system theme's colours are shown as the theme gives them. D56, which held `--muted` at 4.5:1, is withdrawn before it was built. The three comments are corrected (D65).

### UIX-02 (Info): warning text

- **Evidence:** `--yellow` colours the lost reading's line under the preview (`window.rs:238`, on the ground) and Start at boot's warning notes (`startup.rs:153`, on a card). Appendix B: catppuccin-latte 2.31 and 1.98, flexoki-light 2.31 and 1.86, rose-pine 2.05 and 1.87, matte-black 2.90 and 2.58 (its `yellow` is a red), last-horizon 3.25, miasma 3.93 and 3.45, lupine 4.65 and 4.45 (its `yellow` is a blue).
- **Decision:** none (D65). The status dot, the banner's icon and its tint use the theme's `yellow` as given.

### UIX-03 (Info): the accent

- **Evidence:** the accent is the focus ring, the chosen border, an on switch, the scale's bar and the pressed gear's icon. On the card: rose-pine 2.86, white 2.80. On the pressed gear's fill (fg at 0.18 over the ground): rose-pine 2.41, miasma 2.57, nord 2.89.
- **Decision:** none (D65).

### UIX-04 (Medium): the scale marks

- **Evidence:** `app.css` has no rule for `scale > marks`; GTK's theme draws them at `gtkalpha(currentColor, 0.55)`. Dusk 3.94:1, Snowday 3.13:1 (the blend is `#80848c`, the disabled colour itself), visible in `configuration-page.png` and `light-configuration.png` ("Slower … Faster"). The design's Type table already says marks are `--muted`.
- **Decision:** D57 (marks in `--muted`: 5.3 and 6.5:1 in the own themes). Under an Omarchy theme the marks are the theme's own `muted`, as every hint, which in 19 stock themes (20 of 24 on 2026-12-15) is fainter than GTK's 55 per cent (Appendix B, pair 4 against pair 15): the theme's own colour for dim text, where GTK's blend is the disabled colour in every light theme.

### UIX-05 (Medium): the scale's filled bar

- **Evidence:** both own-theme screenshots show a bright blue bar beside an accent switch trough (`configuration-page.png`, `light-configuration.png`, Music card). GTK's `%scale_highlight` has `border: 1px solid $selected_bg_color` and the same background; the app sets only `background-color` (`app.css:343`); the 4 px trough leaves the highlight no inner room, so its border is the bar. The disabled highlight's stock border is transparent, so a disabled bar would vanish; its stock radius is 3 px, so the bar stays round under Sharp.
- **Decision:** D57.

### UIX-06 (Low): the scale's focus ring

- **Evidence:** GTK's theme calls `focus-ring("> trough", $offset: 10px)` for scales; the app's `:focus-visible` outline (`app.css:169`) lands on the scale's own node. A focused scale then likely shows two rings, one in GTK's colour. **Unverified** by pixels: the D64 focus picture proves it either way.
- **Decision:** D57 (`scale > trough { outline-style: none; }`).

### UIX-07 (Medium): GTK's own parts

- **Evidence:** no `tooltip`, `listview > row` or `scrollbar` rule in `app.css`. GTK's theme: tooltips black at 80 % with white text, scrollbar indicator 40 % of the variant's text, the dropdown's chosen row in the variant's menu colour. The built-in variant follows the desktop's preference (GTK's docs for `GtkCssProvider:prefers-color-scheme` cover only that provider's media queries), so the own light theme on a dark desktop gets light indicators on a light window. The design's opacity table says tooltips are `--surface`.
- **Decision:** D58, revised on 2026-12-01 for an Omarchy theme's tooltips and list card (UIX-19).

### UIX-08 (Low): linked toggles

- **Evidence:** `app.css:69–79` gives every `button` `border-style: solid` and `border-radius: var(--radius)` at APPLICATION priority, which beats GTK's `%linked_not_left/right` rules; `light-configuration.png` shows Dark | Light and Opaque | Transparent | Glassy as separate rounded boxes. The design says "the toggles of a group (its two outer corners)"; the mockups draw square inner corners.
- **Decision:** D59 (inner corners square; four borders kept, so frames stay whole).

### UIX-09 (Medium): status messages

- **Evidence:** `window.rs:675–679` (`refreshed`) shows "Refreshed" and announces nothing, while `refusal` (`682–687`) announces; `banners.rs:81–98` shows a banner and announces nothing; the lost reading's line (`window.rs:890–893`) appears silently. WCAG 2.2 SC 4.1.3; WCAG2ICT applies it to software.
- **Decision:** D60.

### UIX-10 (Low): names and a description

- **Evidence:** `config_page.rs:429–437` and `445–458` call `toggle_group(names, None, …)`; the design's names table and Theme card text say the unit's group is named. `show_theme` (`config_page.rs:720–772`) never describes `use_system`; the names table says the warning is its description. The AT-SPI `names` scenario (`odc-ui-e2e/src/scenarios/basics.rs:132–164`) lists the Default Theme groups but not these.
- **Decision:** D61.

### UIX-11 (Low): text that widens

- **Evidence:** `display_page.rs:324–328` (reasons: `wrap` but no `max-width-chars`); `window.rs:397` (`feedback_label`: none); `dropdowns.rs:90–93` (button label: `EllipsizeMode::End`, no `max-width-chars`, so its natural width is the whole label and the GPU box, whose 320 px is only a minimum, grows past the scales).
- **Decision:** D62.

### UIX-12 (Low): dead rule

- **Evidence:** `app.css:332–335` `dropdown.warn > button`; no code adds `warn` to a dropdown (search of `crates/odc-app/src`). It served the fan pickers, removed on 2026-11-18.
- **Decision:** D63.

### UIX-13 (Low): stale design text

- **Evidence and corrections:** Appendix C. Examples: switches "`valign` center" (now `start`, D28); terminal commands and a Copy button in five tables and the Tab order; "the Music group's six tiles"; "33 tokens" (31); "the feedback label stays in the `GtkOverlay` around the window scroller" (around `pages` since Task 29); the scale bar's cause.
- **Decision:** D63; the text is corrected in this sub-phase (done by the designer).

### UIX-14 (Low): screenshots

- **Evidence:** the eight pictures show no header bar (the headless render draws none), no Snowday off screen, no not-available message, no banner, no Startup card (`configuration-startup.png` snapshots the page's viewport, which shows the Theme card), no open GPU list, no focus ring and no Omarchy-like theme. `display-page.png` shows "Unavailable" tiles over the first paint's sample numbers (no readings were sent), so it doesn't show the dashes the state draws.
- **Decision:** D64, revised on 2026-12-01 (the list is in section 7).

### UIX-15 (Low): row titles beside button groups

- **Evidence:** D28 hangs every control from its label block's top. A switch (18 px) then lines up with its title, but a button group or the dropdown (about 34 px) has its text about 8 px below its title's (`configuration-page.png`: "Rotation" against "0°", "Appearance" against "Dark"). The owner's words named the switches; the design extended the rule to every row.
- **Recommendation, asked as Q-UIX-2:** align the title's first line with the control's text for button groups and the dropdown, keeping switches and scales as they are.
- **Decision:** the owner answered yes on 2026-12-01 (plan D13): D68. The method is a vertical `GtkSizeGroup` pairing the title with the control, not baseline alignment: GTK's `GtkDropDown` reports no baseline (its template, GTK's source read 2026-12-01).

### UIX-16 (Info): a chosen toggle's label

- **Evidence:** `--fg` on the selected fill (alpha 0.18 from `shell.toml`) over the card: everforest 4.35, gruvbox 4.38 (Appendix B). The label is text (WCAG 1.4.3).
- **Decision:** none. Q-UIX-1 asked whether to lower that alpha until the label reads; the owner's rule answers it (D65): the selected fill keeps `shell.toml`'s alpha.

### UIX-17 (Info): control borders under Omarchy

Borders at 0.40 give 1.8 to 3.7:1 (Appendix B); hover at 0.25 weakens them. WCAG 1.4.11 asks no boundary of a button its text identifies (Understanding 1.4.11), the tiles have captions and pictures, and an off switch's state is its knob's position (8:1 or more). The alphas are `shell.toml`'s by the owner's rule, which D65 confirms. No change.

### UIX-18 (Info): motion

The tiles' motion has no pause control (owner D5; WCAG 2.2.2 knowingly unmet, as the design says). Flash: the general flash threshold is a combined area of 25 % of a 10° field (a 341 × 256 px rectangle at 1024 × 768). A Music tile's dots cover at most about 2,000 px², six tiles fit in such a rectangle, and only a fraction of their dots change at a step; the preview's spectrum changes a few dozen 12 px dots a step. **Estimated below the threshold**; not measured (no flash-analysis tool was run). The design's "hasn't been assessed" becomes this estimate (D63).

### UIX-19 (Low): tooltips and the open list under Omarchy

- **Evidence:** Omarchy's generated `shell.toml` (its template, read 2026-12-01) has `[tooltip]`, "Hover tooltips across the bar, panels, and buttons" (`background` at `background-alpha` 0.97, `text`, `border = "hyprland.active-border-foreground"` at 1.0), and `[popups]`, "Shared by every bar flyout (dropdowns, OSD, popup cards)" (`background` at 1.0, `text`, `border = "hyprland.active-border"` at 1.0, `border-width` commented out). `[hyprland]` holds `shell_gradient hyprland_active_border accent` and `… foreground`, which `omarchy-theme-set-templates` renders as the theme's own `hyprland_active_border` (a gradient in three stock themes), or else its accent or its foreground. The app reads only `[controls]` (`theme.rs:317–370`); `app.css:300–314` draws `popover > contents` in `--surface` with a `--line` border; tooltips have no rule (UIX-07), and D58 as decided on 2026-11-26 drew them in `--surface`, opaque, under every theme.
- **Effect:** under an Omarchy theme a tooltip and the open GPU list differ from Omarchy's own: the list a step lighter than Omarchy's flyouts, with a hairline where Omarchy draws its active border; a tooltip opaque where Omarchy's are 0.97.
- **Decision:** D58, revised: a tooltip takes `[tooltip]` and the list's card `[popups]` under an Omarchy theme; the own themes keep D58's first values.

### UIX-20 (Low): two of Omarchy's values not followed

- **Evidence:** `window_style.rs:21–27` gives Transparent 0.985 whatever the window's state; Omarchy's `transparent_window` gives `0.985 0.96`, active and inactive (`default/hypr/helpers.lua:327–328`, read 2026-12-01), and the PRD records both ("0.985 active, 0.96 inactive"); the design's opacity table set 0.96 aside ("2.5 points no one can see"). `theme.rs:290` gives an Omarchy theme without `selection` its accent at `SELECTION_ALPHA`, 0.25, which is the own theme's (Task 11), where the design's Tokens section says 0.35, Omarchy's `selection-fill-alpha`.
- **Effect:** an inactive see-through window shows 1.5 per cent of the backdrop where Omarchy's show 4. The `selection` fallback has no visible effect: nothing draws `--selection` (D48), and every stock theme gives the key.
- **Decision:** D66.

### UIX-21 (Low): the chosen state under Omarchy

- **Evidence:** `app.css:100–105` draws `button:checked` and `flowboxchild.tile.selected` with `border-color: var(--accent)` under every theme; `theme.rs:50–52` reads `selected-border` and no rule uses it. Omarchy's `[controls]` gives the chosen state `selected-border` (its foreground) at 1.0 with `selected-border-width = 0`, so no border; its `[image-picker]` frames a chosen picture in the accent at 1.0 and the others in the foreground at 0.28. Without the frame, a chosen tile differs from the others by its fill alone, about 1.45:1 under nord (0.18 against 0.04 of the foreground over the ground, by hand), and by its missing outline.
- **Recommendation, asked as Q-UIX-4:** each kind as Omarchy draws it: a tile as its picture picker, a toggle as its controls.
- **Decision:** the owner chose that option on 2026-12-01 (plan D13): D67.

### UIX-22 (Medium): a focus ring on every box around the focused control

- **Evidence:** found by the implementer on 2026-12-02 in the pictures D64 added (section 9): `focus-display-{dusk,snowday}`, `focus-configuration-{dusk,snowday}` (S-9) and `omarchy-faint-{dark,light}-{display,configuration}` (S-11), where every outline around the groups and cards is such a ring, nested. `app.css:219`, `:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }`, there since `33112d0` (2026-11-06), matches every widget GTK marks `:focus-visible`, and GTK marks the focus widget and every ancestor ("Set on focus widget and all ancestors, unlike CSS", docs.gtk.org, CSS Overview; in GTK 4.24.1's `gtkwindow.c`, `gtk_window_set_focus_visible` and `synthesize_focus_change_events`); only the focus widget also has `:focus`. S-9's checks read only the pixel 2 px outside the focused control, so they passed.
- **Effect:** with the keyboard, the control that has focus sits inside four or five nested accent outlines, so the eye has to search for it; under an Omarchy theme the rings read as borders on the groups and cards. WCAG 2.4.7 is met (focus is visible), but its indicator no longer singles out the control.
- **Decision:** D69: the ring rule takes `:focus:focus-visible`, as GTK's own theme writes its rings; the implementer's local try showed only the focused control ringed and S-9's checks passing.

### UIX-23 (Low): the picker's frame is 3 px

- **Evidence:** the code review (CRV-05), and the designer's own reading of Omarchy's packaged shell on 2026-12-02: `plugins/image-picker/ImagePicker.qml:834–835` strokes each picture's edge with `strokeColor: item.selected ? root.selectedBorder : root.unselectedBorder` and `strokeWidth: item.selected ? 3 : 1`. D67 framed a chosen tile in 2 px (its 1 px border and a 1 px inset ring, `app.css`), a width section 10 had left unverified.
- **Effect:** under an Omarchy theme the chosen tile's frame is a pixel thinner than the picker's, where the owner asked for a tile "framed as Omarchy's picture picker frames a chosen picture" (plan D13). The unchosen tiles' 1 px matches in every stock theme.
- **Decision:** D67, revised: a 3 px frame, its border and an inset ring of 3 px less the border's width (`--pick-ring`), inside the tile.

### UIX-24 (Low): keys and fallbacks Omarchy's shell has and the app hasn't

- **Evidence:** the code review (CRV-04), checked by the designer in Omarchy's packaged shell on 2026-12-02:
  - `Commons/Style.qml`: `pressed-color` (without it, the hover colour: `styleString("pressed-color", hoverColorToken)`), `hover-cursor-border-width` (without it, the normal width) and `focus-border-width` (without it, the hover width), with the comment "Set a state's border width to 0 to drop that border". The app fills a pressed control in `normal-color` (decisions log D32) and draws hover and focus at the normal width.
  - `Commons/Color.qml`: a missing `[image-picker]` `unselected-border` is the foreground and its alpha 0.28, a missing `selected-border` the accent at 1.0; a missing `[popups]` `border` is the accent and a missing `[tooltip]` `border` the foreground. The app took `[controls]`' normal border for the first (D67) and the `[hyprland]` keys for the others (D58).
  - `Ui/Dropdown.qml:30` draws a list's border at `[controls]` `normal-border-width` when `[popups]` gives none, and `Ui/Button.qml:83` a button's tooltip at `[tooltip]` `border-width` or else `Math.max(1, Style.normalBorderWidth)`, both through `Commons/Border.qml` (`surfaceWidths`). The app drew both at 1 px.
  - No stock theme is affected: their `shell.toml` is Omarchy's template (no `pressed-color`, every border key given, hover and focus widths of 1, no `[popups]` width), and the local check of D65 found no problem line in the 23.
  - Not this finding's: the colour forms Omarchy accepts and the app doesn't (palette roles, `transparent`, references, `#RGB`, decimal `rgb()` and `rgba()`, `0xAARRGGBB`), which P10-05 lists and which wait for the owner as Q-CRV-1 (answered on 2026-12-04: UIX-25).
- **Effect:** a theme that ships its own `shell.toml` with these keys, or without some, looks different in the app than on Omarchy's own surfaces, which plan D12 asks the app not to do.
- **Decision:** D70 for the colours (under D12) and the widths (sorted under D13); D67, revised, for the picker's fallbacks. Decisions log D32's `[controls]` fallbacks (a missing `pressed-color`, border or focus colour, a missing alpha) differ from Omarchy's too; D32 is the owner's, so they stood and were a question, Q-UIX-5. **Q-UIX-5 answered on 2026-12-04** (plan D14, "all as recommended"): **D73** (2026-12-07), Omarchy's own `[controls]` fallbacks under an Omarchy theme, each checked again in its packaged shell on 2026-12-07 and each as read on 2026-12-02. Three it adds, which the first reading didn't list: `focus-color`'s words `hover`, `hover-cursor` and `inherit`; `[style]`, `[controls]`' old name; and Omarchy's defaults when the file or the section is missing. No value differs from the list in the question.
- **Decision (2026-12-15), the user's own `shell.toml`:** one more file Omarchy's shell reads and the app didn't, `~/.config/omarchy/shell.toml`, merged over the theme's with the user's keys winning (`shell/Commons/Color.qml`, `userShellFile` and `mergeShell`, read 2026-12-15), was the owner's question Q-UIX-6 (c). **Answered on 2026-12-15** (plan D15, as recommended, a change of scope): **D78**, the file found as Omarchy's shell finds it (from `HOME`, not `XDG_CONFIG_HOME`), a test flag `--omarchy-config`, read only while the Omarchy theme is followed, merged key by key over the theme's with D71 to D73 applied to the merged keys, `[font]` unread (D13), its refused values named under its own label, and watched live; and **D79** (UIX-27), how all three files are read.

### UIX-25 (Low): the colour forms, the references and the file's syntax

- **Evidence:** the code review (CRV-04, Q-CRV-1), checked again by the designer in Omarchy's packaged shell on 2026-12-07 (each file by its path inside the shell):
  - `shell/Commons/BorderGeometry.js`, `canonicalColor`: `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `rgb(RRGGBB)`, `rgba(RRGGBBAA)`, decimal `rgb(r,g,b)` and `rgba(r,g,b,a)` without spaces (channels clamped to 0 to 255 by `padHex`, the alpha by `clampAlpha`), and `0xAARRGGBB`; any other text comes back as written.
  - `shell/Commons/Color.qml`, `flatColor`: a value's first part that isn't an angle (`firstColorToken`), followed as a `section.key` reference, lowercased, until a key repeats (then the fallback); then the roles `foreground`, `text`, `accent`, `urgent`, `muted`, `background` and `transparent`; then `canonicalColor`; anything else the fallback.
  - `shell/Commons/Color.qml`, `parseShell`: the file is read line by line, not as TOML, and takes "quoted strings, bare numeric values, bare width lists, and bare role names", with inline comments; any other line is skipped.
  - The app (`crates/odc-app/src/theme.rs`, read 2026-12-07): `one_colour` takes `#RRGGBB`, `#RRGGBBAA`, `rgb(` with six digits and `rgba(` with eight, case-sensitive; `Section::resolve` follows one `hyprland.<key>` reference from `[tooltip]` and `[popups]`; `shell_table` parses the file as TOML, and a file TOML refuses gives "shell.toml: not TOML (…); the default controls are used".
  - Omarchy's `omarchy-theme-set-templates`: a theme that ships its own `shell.toml`, or a `shell.<section>.toml` that replaces a section, keeps it as written (`render_templates`, `apply_shell_section_overrides`). No stock theme does for a section the app reads, so no stock theme is affected: the template writes `#RRGGBB`, gradients of `rgba(RRGGBBAA)`, and `hyprland.` references, all quoted, and every line is within both readers.
- **Effect:** a theme's own `shell.toml` that writes `normal-color = "accent"`, `rgb(18,52,86)` or a reference to a key of its own, a form Omarchy's template documents, takes the fallback in the app; and one that writes a bare role (`normal-color = accent`) or a bare width list (`normal-border-width = 1 2`), which Omarchy's reader takes and TOML refuses, loses every `shell.toml` value in the app, which then takes its fallback for each of them.
- **Decision:** **D71** (every form, one set for every colour key; the file read as Omarchy's `parseShell` reads it; each form still parsed into numbers and written back as numbers, P10-05's reason) and **D72** (references in chains, and how a chain ends: a loop, a missing key and more than 16 references give the fallback and a line), the owner's answer to Q-CRV-1 of 2026-12-04 (plan D14). This widens P10-05's list, the owner's of 2026-10-27.
- **Decision (2026-12-15), a colour's own alpha and the alphas' forms:** two differences D71 kept by owner decisions were the owner's question Q-UIX-6 (a) and (b): a colour's own alpha, which the app multiplied by its key's alpha everywhere (decisions log D39) where Omarchy's shell replaces it in a fill and multiplies it in a border, and an alpha outside 0 to 1 or in quotes, which the app refused (P10-05) where Omarchy's readers clamp the first and read the second through JavaScript's `Number`. **Answered on 2026-12-15** (plan D15, as recommended): **D76** (replaced in `[controls]`' five fills, `[tooltip]`'s and `[popups]`' `background` and `[image-picker]`'s two frames; multiplied in every border, as before) and **D77** (an alpha read as Omarchy's three readers read it: a quoted text through `Number`'s grammar, a non-finite result refused as before, a value outside 0 to 1 clamped with a line). P10-05 is widened again; its reason stands: only numbers the app parsed reach the CSS. No stock theme changes (D80).

### UIX-26 (Low): a refusal at the PC worded as a remote session's

- **Evidence:**
  - Since `a3b489a` (Sub-phase 9's architecture follow-up, the owner's answer Q1, plan D14), a polkit check that gets no answer within 5 s refuses the call with `NotAuthorized` (`docs/spec/dbus.md`, lines 23 and 24; `crates/odc-service/src/polkit.rs`, `failed`). An administrator's own polkit rule could refuse the session at the PC before, and still can.
  - The service also refuses `Watch()` and `WatchFrames()` with `NotAuthorized` when the bus doesn't say whose the caller is (`crates/odc-service/src/dbus.rs`, `add_watch`), and writes each refusal to its journal with its reason (`Shared::refusal`): a notice when polkit says no, a warning when the check fails or gets no answer (`Shared::check`). Plan D14's Q5, still to be built, keeps the first such line from each caller and then at most one a minute, with a count: each run of the app is a caller of its own, so its first refusal stays in the journal.
  - The app maps every `NotAuthorized` to its own words (`crates/odc-app/src/client.rs`, `reason` and `connect_once`): a refused `Watch()` or `GetState()` shows "OpenDeepCool can be used only from the session at the PC" and "This session is remote or not the active one." (`model.rs`, `NOT_AVAILABLE_HEADING`, `NOT_AVAILABLE_TEXT`); a refused change or Refresh "Not changed." or "Not refreshed." and "This session may not change settings." (`ui/mod.rs`, `refusal_text`).
  - The app already reads logind's `Active` and `Remote` of its own session, for the off screen's switch (`startup.rs`, `may_flip`: active and not remote, and true when logind can't tell; read at start and at each change of either property, `client.rs`, `session_changed`).
- **Effect:** the user at the PC, whose polkit has stopped answering, is told the session is remote or not the active one, which is false, and nothing points to the journal, which says what happened.
- **Decision:** **D75**: the words by logind's view, never by the error's text, so the contract is kept (one error name, its text never parsed). A remote or inactive session keeps today's words; any other session, logind's view unknown included, gets "OpenDeepCool isn't allowed in this session" and "The service refused this session. The journal says why.", and a refused change "The service refused it. The journal says why.". These are true of every refusal; words naming polkit wouldn't be, for `add_watch`'s.

### UIX-27 (Low): the theme's files read whole, unguarded, and an unreadable one taken as missing

- **Evidence** (read 2026-12-15):
  - `crates/odc-app/src/ui/omarchy.rs`, `load`: both of the theme's files are read with `fs::read_to_string(d.join(name)).ok()`. Nothing checks the file's kind or its size, and every error (a permission refused, a file that isn't UTF-8, a folder in the file's place) becomes `None`, the same as a missing file, with no line: for `colors.toml` the journal says only "theme: no Omarchy theme", and for `shell.toml` "shell.toml: missing; Omarchy's own defaults are used", which names the wrong cause.
  - `LiveTheme::first` and `LiveTheme::reload` run on the GTK main loop (the reload from a `glib::timeout_add_local_once` after the 150 ms of quiet), so a read that blocks freezes the window.
  - fifo(7) (read 2026-12-16): "Normally, opening the FIFO blocks until the other end is opened also." A FIFO named `colors.toml` or `shell.toml` therefore freezes the window at the start or at the next reload; open(2) (read 2026-12-16): `O_NONBLOCK` has "no effect for regular files", and with it a FIFO opens for reading "even if no one has opened on the write side yet" (fifo(7)).
  - D78 adds a third file, the user's own `~/.config/omarchy/shell.toml`, which lives outside the theme's folder and is often a link (a dotfiles folder), so its kind is less certain than a theme file's.
  - The service already bounds its own settings file (`crates/odc-service/src/settings.rs`: a plain file of at most 64 KiB).
- **Effect:** robustness, not security: the files are the user's own, and no one else can put a FIFO or a huge file in their place, so nothing crosses a privilege boundary. A mistake (a tool's FIFO, a folder left where a file was) freezes the window, and a permission or encoding problem is reported as a missing file.
- **Decision:** **D79**: all three files opened read-only without blocking, checked on the opened file, refused unread when not a plain file or over 1 MiB (1,048,576 bytes), read up to 1 MiB and one byte, refused when not UTF-8 or on any other error; a link followed, one that names nothing missing; each refusal named in one line with its cause (``colors.toml: can't be read (‹why›); there is no Omarchy theme``, ``shell.toml: can't be read (‹why›); Omarchy's own defaults are used``, ``~/.config/omarchy/shell.toml: can't be read (‹why›); it isn't used``).

## 6. Evidence

- File and line references are in each finding.
- Every contrast figure is in Appendix B, with how it was computed.
- Screenshot regions: the scale bars and marks in the Music card of `configuration-page.png` and `light-configuration.png`; the linked toggles in the Theme and Display cards of `light-configuration.png`; the title offsets in `configuration-page.png`; the first-paint numbers under "Unavailable" in `display-page.png`; the page viewport in `configuration-startup.png`.
- GTK's theme rules (marks, highlight, focus ring, tooltip, scrollbar, dropdown rows, linked buttons): GTK's `gtk/theme/Default/_common.scss` on its main branch, read 2026-11-26. That the installed GTK (4.24) has the same rules is **unverified**; the D64 pictures prove the result.
- Omarchy: the 23 stock `colors.toml` files and the `shell.toml` template, read 2026-11-26 (Omarchy's own package files; referred to by theme name only; 24 files on 2026-12-15, section 12); on 2026-12-01 the template's other sections, the renderer's `shell_gradient`, the window helpers and toggles, the workspace modes and the themes' `hyprland.lua` (section 12).
- For D69, read 2026-12-02: GTK 4.24.1's `gtkwindow.c` (`gtk_window_set_focus_visible`: `GTK_STATE_FLAG_FOCUS_VISIBLE` on the focus widget and each ancestor; `synthesize_focus_change_events`: `GTK_STATE_FLAG_FOCUSED` on the new focus widget alone), `gtkwidget.c` (`GTK_STATE_FLAGS_DO_SET_PROPAGATE`: only insensitive and backdrop pass down to children) and its Default theme's `_drawing.scss` (the `focus-ring` mixin, `$focus-state: 'focus:focus-visible'`); docs.gtk.org's CSS Overview (`:focus-visible` "Set on focus widget and all ancestors, unlike CSS"); MDN's `:focus-visible` (in a browser it "applies while an element matches the `:focus` pseudo-class"). Section 12 has the links.
- GTK 4 and libadwaita, read 2026-12-01: `:backdrop` is `GTK_STATE_FLAG_BACKDROP`, "a background toplevel window"; custom properties and `:root` work since 4.16; neither documentation says whether a custom property set on a widget reaches its children, nor what `:root` matches for a tooltip's own surface (**unverified**; section 10).

## 7. Proposed improvements and justification: the implementation list

Each item: the decision, the files and widgets, the exact values, and the acceptance check. The design's rows D57 to D75 carry the reasons (D71 to D75 added on 2026-12-07, for Sub-phase 9, at the end of this section). **D56 is withdrawn (D65) and isn't built:** no `theme::readable`, no floor in `theme()`, none of its tests. **Order of commits:** one per decision (AGENTS.md rule 4; plan D4), each with its tests; the design, the mockups, the spec's two lines and this report in their own commit.

### D57: the scales (UIX-04, -05, -06)

- **`app.css`:** in the existing scale rules:

```css
scale > trough {
  background-color: var(--ctl-normal-fill);
  border: 1px solid var(--ctl-normal-border);
  border-radius: var(--radius-bar);
  outline-style: none;
}

scale > trough > highlight {
  background-color: var(--accent);
  border-color: var(--accent);
  border-radius: var(--radius-bar);
}

/* The scale's marks are hints: --muted, not GTK's 55 per cent of the text, which is the disabled
   colour in a light theme (design, D57). */
scale > marks {
  color: var(--muted);
}

scale:disabled > trough > highlight {
  background-color: var(--disabled);
  border-color: var(--disabled);
}
```

- **Acceptance** (weston, Dusk, Snowday and the made-up Omarchy-like themes of S-11): for both scales, a pixel in the middle of the filled bar (half way between the trough's left end and the knob, on the trough's middle row) is `--accent` (±2 per channel); the strongest pixel of the "Moderate" mark is nearest `--muted` among `--fg`, `--muted` and `--disabled` (the made-up themes keep those three at least 24 levels apart in some channel); with the scale focused and focus visible, the pixel 2 px outside the scale's box, half way along its top, is `--accent`, and the pixel 10 px above the trough's middle is the card's colour (no second ring).
- **Mockups:** the marks are `--muted` and all alike (`mockups-src/app.css`, 2026-11-26); since 2026-12-01 `app.js` no longer gives the current stop a class no rule styles. Done by the designer.

### D58, revised: GTK's own parts, and an Omarchy theme's tooltips and open list (UIX-07, UIX-19)

- **`crates/odc-app/src/theme.rs`:**
  - `Tokens` gains `tooltip: Surface` and `popups: Surface`, with `pub struct Surface { pub bg: Rgba, pub fg: Rgb, pub border: Rgba, pub border_width: Widths }`.
  - `Tokens::default_theme`: both are `Surface { bg: Rgba { rgb: p.surface, alpha: 1.0 }, fg: p.fg, border: Rgba { rgb: p.fg, alpha: 0.12 }, border_width: Widths([1.0; 4]) }` (the look D58 first decided).
  - `theme()` reads `shell.toml` `[tooltip]` and `[popups]` after `[controls]`, each with a reader like `controls`':
    - keys: `background`, `background-alpha`, `text`, `border`, `border-alpha`; `[popups]` also `border-width` and its per-side keys `border-width-top`, `-right`, `-bottom`, `-left` (its comment's four sides, read as `[controls]`' widths, decisions log D30);
    - a colour value of the form `hyprland.<key>`, the one reference the template writes, is replaced once by `[hyprland]` `<key>`'s value, which is parsed like any `shell.toml` colour: a gradient gives its first colour, and a colour's own alpha is multiplied by its `*-alpha` key (decisions log D39). A reference to a key `[hyprland]` lacks, or of any other shape, is rejected like a bad colour;
    - a missing or rejected key takes what Omarchy's template writes, with this theme's own colours, and one problem line names it (one line for a whole missing section, as for `[controls]`): `background` this theme's `background`; `text` its `foreground`; the tooltip's `border` `[hyprland] active-border-foreground`, or else its `foreground`; the list's `border` `[hyprland] active-border`, or else its `accent`; an alpha 1.0 (the own theme's, decisions log D32's rule); a width 1 px (D30). A missing or unreadable `shell.toml` gives the same fallbacks, under the one line it already logs. **Since D70** (2026-12-02), as Omarchy's own shell falls back: the tooltip's missing `border` is the theme's `foreground` and the list's its `accent`, without the `[hyprland]` keys; the list's missing width is the normal width; and the tooltip reads `border-width` too, without one the normal width and at least 1 px.
  - `root()` writes seven tokens: `--tip-bg` and `--tip-border` (`rgba`), `--tip-fg`; `--pop-bg` and `--pop-border` (`rgba`), `--pop-fg`, `--pop-border-width` (written as `--ctl-normal-border-width` is).
- **`app.css`:** the `.card, popover > contents` group keeps only the radius, the card takes its own colour, and the new rules replace `popover > contents { border: 1px solid var(--line); }`. The list view inside the card paints no background and takes the card's text colour, in a rule before the rows' (`popover listview`, which this list first missed: GTK's own theme gives a list view a background and a text colour, which covered the card; section 9):

```css
.card,
popover > contents {
  border-radius: var(--radius-box);
}

.card {
  background-color: var(--plate);
  color: var(--fg);
  padding: 14px 16px;
}

/* GTK's own parts in the window's tokens (design, D58): its built-in theme takes its light or dark
   variant from the desktop's preference, which need not be the window's theme. A tooltip and the
   open list's card are an Omarchy theme's own [tooltip] and [popups], and the design's choice in
   OpenDeepCool's own theme: the --tip-* and --pop-* tokens (D58, revised on 2026-12-01). */
tooltip,
tooltip.background {
  background-color: var(--tip-bg);
  background-clip: border-box;
  color: var(--tip-fg);
  border: 1px solid var(--tip-border);
  border-radius: var(--radius-box);
}

popover > contents {
  background-color: var(--pop-bg);
  color: var(--pop-fg);
  border-style: solid;
  border-width: var(--pop-border-width);
  border-color: var(--pop-border);
}

/* GTK's own theme gives a list view a background and a text colour of its own (found in a
   render, 2026-12-01), which covered the card: the list shows the card through, in its text. */
popover listview {
  background-color: var(--none);
  color: var(--pop-fg);
}

popover listview > row:hover {
  background-color: var(--ctl-hover-fill);
}

popover listview > row:selected,
popover listview > row:selected:hover {
  background-color: var(--ctl-selected-fill);
  color: var(--pop-fg);
}

scrollbar {
  background-color: var(--none);
}

scrollbar slider {
  background-color: var(--ctl-normal-border);
}

scrollbar slider:hover,
scrollbar slider:active {
  background-color: var(--fg);
}
```

- **Tests** (unit, `crates/odc-app/src/theme/tests.rs`): (1) in the own themes the seven tokens are `--surface` at alpha 1, `--fg`, `--fg` at 0.12 and `1px`; (2) the fixture `SHELL` gains made-up `[hyprland]`, `[tooltip]` and `[popups]` sections, one border a `hyprland.` reference to a two-colour gradient with alphas, and each token is its value as given (the gradient's first colour at its own alpha times `border-alpha`); `a_whole_omarchy_theme_gives_its_own_root_block`'s `ROOT` gains the seven tokens (and D66's four) and stays free of problems; (3) each missing key takes the template's value with this theme's colours and names the key, a missing section gives one line, and a reference to a key `[hyprland]` lacks falls back with a line; (4) the stylesheet test: `tooltip` and `popover > contents` use only `--tip-*`, `--pop-*` and `--radius-box`.
- **Acceptance** (weston): (1) on an output short enough for the Configuration page to scroll, with `gtk-overlay-scrolling` false in the test process, the slider's middle pixel is `--ctl-normal-border` over the ground (±3), in Dusk and Snowday; (2) the open GPU list (S-8, its popover rendered by `WidgetPaintable` if GTK allows): in Dusk and Snowday the card is `--surface` and the chosen row `--ctl-selected-fill` over it; in the made-up dark Omarchy-like theme of S-11 the card's middle pixel is its `[popups]` `background` (±2) and a pixel of its border the resolved `border`; if the popover can't be rendered in the test, section 9 says so (pixels unverified); (3) tooltips: the unit and stylesheet tests above; their pixels stay **unverified** (a tooltip needs a pointer hover the headless tests don't drive). Whether the `:root` tokens reach a tooltip's own surface is **unverified** too: if the implementer finds they don't, section 9 says so and the design decides the fix.
- **Mockups:** done by the designer (`mockups-src/app.css`: the open list's card takes `--pop-bg` and `--pop-border`, set by each theme block, the sample Omarchy theme's from its `[popups]` as Omarchy's template writes it; no shadow, as the app draws none). Regenerate: `cargo run -p odc-mockups -- docs/design/mockups`, then `cargo test -p odc-mockups`.

### D59: linked toggles (UIX-08)

- **`app.css`:**

```css
/* A row of linked toggles is one control: only its two outer corners are rounded (design, D59).
   Each toggle keeps its four borders, so a chosen one's frame stays whole. */
.linked > button:not(:first-child) {
  border-top-left-radius: 0;
  border-bottom-left-radius: 0;
}

.linked > button:not(:last-child) {
  border-top-right-radius: 0;
  border-bottom-right-radius: 0;
}
```

- **Acceptance** (weston, own theme, Rounded): the pixel 1 px in from the top-right corner of "Dark" (Appearance) is its border's colour, not the card's; the group's outer top-left corner pixel is the card's (rounded); under Sharp both are the border's.
- **Mockups:** done by the designer (`mockups-src/app.css`: no overlap between toggles, the frame comment updated). Regenerate: `cargo run -p odc-mockups -- docs/design/mockups`, then `cargo test -p odc-mockups`.

### D60: announcements (UIX-09)

- **`crates/odc-app/src/ui/window.rs`:**
  - `refreshed()`: after `show_feedback("Refreshed", …)`, announce `"Refreshed"` through `self.0.announcer`.
  - `render()`, `View::Normal`: keep the last announced banner text (a `banner_said: RefCell<Option<String>>`, as `note_said`); when a banner shows whose text `"{bold} {rest}"` differs from it, announce that text; when no banner shows, set it to `None` without announcing. Not in the other views.
  - `show_column()` (Normal view only): keep the last announced reason line (`reason_said`); when `column.reason` is `Some(text)` and differs, announce `text`; on `None`, reset.
- **Acceptance** (window tests with `shown_saying`): a confirmed Refresh records "Refreshed"; a `not-found` state records the banner's text once, a second identical state nothing more, `no-access` its own text, back to `connected` nothing; the saved mode losing a reading records "‹metric›: ‹reason›. The cooler shows dashes until it's back." once.

### D61: names and a description (UIX-10)

- **`crates/odc-app/src/ui/config_page.rs`:** `toggle_group(names, Some("Rotation"), &ROTATIONS, …)` and `toggle_group(names, Some("Temperature unit"), &UNITS, …)`; in `show_theme`, `names.describe(&self.use_system, (!card.use_system_sensitive).then(|| card.line.text()))` (the warning's text when insensitive; none otherwise).
- **Acceptance** (AT-SPI): `basics.rs`'s `names` list gains `("group", "Rotation")` and `("group", "Temperature unit")`; the basics scenario adds `run.expect_description("switch", "Use system theme", "OpenDeepCool can't find the system's theme and is using its own.")` where it checks the switch insensitive.

### D62: text widths (UIX-11)

- **`crates/odc-app/src/ui/display_page.rs`:** the group reasons label gains `.max_width_chars(30)`.
- **`crates/odc-app/src/ui/window.rs`:** `feedback_label.set_max_width_chars(60)`.
- **`crates/odc-app/src/ui/dropdowns.rs`:** the button's label takes `.ellipsize(gtk::pango::EllipsizeMode::Middle)` (was `End`) and `.max_width_chars(30)`.
- **Acceptance** (weston, Dusk): (1) a made-up 120-character reason under Temperature leaves the Temperature column's width as without it (±1 px), the label wrapped; (2) a refusal with a made-up 200-character reason gives a notice no wider than the right panel less 36 px; (3) two alike GPUs with a long made-up product name, one chosen by hand: the GPU box is 320 ± 1 px wide (the scales' width) and its button label's layout is ellipsized; picture `configuration-two-gpus-dusk`.

### D63: dead rule and design text (UIX-12, -13)

- **`app.css`:** delete the rule `dropdown.warn > button { border-color: var(--yellow); }` and its comment (lines 332–335).
- **Design text:** done by the designer (Appendix C). **Acceptance:** the guard's checks and `cargo test -p odc-mockups` pass.

### D64, revised: screenshots of every page and state (UIX-14)

Each test saves its picture with `save_png` to `target/tmp/<test>/<name>.png` and asserts what its line says. `-dusk` and `-snowday` pictures are taken in OpenDeepCool's own theme with the system theme off and `DarkTheme` set.

| # | Picture(s) | State | Asserts |
|---|---|---|---|
| S-1 | `display-states-{dusk,snowday}` | Readings sent (the sample readings without GPU load and GPU temperature), both listed in `UnavailableReasons`, mode 9 saved | an unavailable tile's lit dot is `--disabled`; the saved tile's dashes are `--fg`; the reason lines and the preview's reason line show |
| S-2 | `configuration-top-{dusk,snowday}` | Two GPUs, Automatic | the GPU row and its "Using …" line show (replaces nothing: `configuration-page` stays); D68's checks (1), (2) and (4); D67's own-theme checks (the chosen toggle's border `--accent`, no class `omarchy`) |
| S-3 | `configuration-end-{dusk,snowday}` | The page scrolled to its end; Start at boot "Not fully on" | D57's pixels; the note shows. **The existing `configuration-startup` picture is taken the same way** (scrolled to the end), so it shows the Startup card |
| S-4 | `off-screen-snowday`, `off-screen-not-running-dusk` | The service down: "is off" in Snowday; "isn't running" with the failed note in Dusk | the heading's text and the status dot's class |
| S-5 | `not-available-{dusk,snowday}` | `GetState` refused, in a session logind reports remote (`may_flip` false; since D75, 2026-12-07) | only the message shows, in its remote words |
| S-6 | `banner-not-connected-{dusk,snowday}`, `banner-no-access-{dusk,snowday}` | Each cooler state | the banner's tint pixel is `--banner-warn` or `--banner-error` |
| S-7 | `header-{dusk,snowday}` | The Configuration page shown (gear pressed) | the header bar alone, if GTK maps it in the headless session; otherwise the test records that it isn't drawn there and checks the gear's state instead |
| S-8 | `gpu-list-{dusk,snowday}`, `gpu-list-omarchy-dark` | The GPU list open; the last in the made-up dark Omarchy-like theme | D58's pixels: the chosen row's fill, and in the Omarchy-like theme the card's `[popups]` background and border as given; if the popover can be rendered |
| S-9 | `focus-display-{dusk,snowday}`, `focus-configuration-{dusk,snowday}` | Focus visible (`set_focus_visible(true)`) on a tile; then on a toggle, the Peak dots switch and a scale | the pixel 2 px outside each focused widget's box is `--accent`; D57's no-second-ring pixel; D69's check: no ring on any box that holds the focused control (the window rendered with focus hidden and shown, compared) |
| S-10 | `theme-switch-1` … `-4` | Dusk → Snowday → the made-up dark Omarchy-like theme → Dusk, on the Display page and the Configuration page | after each switch, the ground, a card, a page title's strongest pixel, a tile's fill or border, the Peak dots trough, a scale's bar, the preview's frame and a lit and an unlit dot are the new theme's values; in the Omarchy-like theme exactly its keys and `[controls]` alphas as given (the ground its `background`, the bar its `accent`, a tile's fill its `normal-color` at `normal-fill-alpha` over the ground and, since D67, its border the picker's `unselected-border` at its alpha over that fill, as GTK paints a fill under its border): nothing keeps an old colour, and nothing is moved |
| S-11 | `omarchy-faint-{dark,light}-{display,configuration}` | The two made-up Omarchy-like themes (below); the Display page in S-1's state, the Configuration page with focus visible on a toggle | every value as the theme gives it: a hint's and a scale mark's strongest pixels are its `muted` (±3 per channel), the preview's reason line its `yellow`, the focus ring its `accent`, a chosen toggle's fill its `foreground` at `selected-fill-alpha` over the card, a control's border its `foreground` at `normal-border-alpha` over the control's own fill, the Default Theme section's text its `foreground` over `lighter_background` at 40 or 55 per cent; nothing is moved toward a contrast floor; and D67's checks (1) to (10), with focus visible on the chosen tile in the Display picture; D69's check on the chosen tile and the chosen toggle |
| S-12 | `configuration-two-gpus-dusk` | D62 (3) | as D62 |
| S-13 | `display-long-reason-dusk`, `feedback-long-dusk` | D62 (1) and (2) | as D62 |
| S-14 | `backdrop-transparent-omarchy` | The made-up dark Omarchy-like theme, Omarchy's Transparent (no toggle file), the window made inactive by presenting a second toplevel in the test process | the ground's alpha is 0.96 (±0.004) while inactive and 0.985 once active again; with the own theme in Transparent, 0.985 in both. If the headless session can't make the window inactive, section 9 says so; the unit tests still pin the tokens and the rules |
| S-15 | `omarchy-fallbacks-{display,configuration,gpu-list}` | The third made-up Omarchy-like theme (below), dark; the Display page in S-1's state; the Configuration page with two GPUs and the list open, the list saved beside the page as `-gpu-list`, since GTK draws it on a surface of its own (added 2026-12-02, D67 revised and D70; the third name added to this row on 2026-12-07, D74) | each ±2 per channel: (1) an unchosen tile's border pixel is the theme's `foreground` at 0.28 over the tile's fill over the ground (the picker's fallback); (2) the chosen tile's frame is 3 px over its 2 px border: the pixels 0, 1 and 2 inside its top edge are the `accent`, the pixel 3 inside its fill; (3) an unchosen Rotation toggle given GTK's pressed state (`StateFlags::ACTIVE`) has `pressed-color` × `pressed-fill-alpha` over the card at its middle, away from its label; (4) an unchosen Rotation toggle given the hover state (`StateFlags::PRELIGHT`) has no outline, its border pixel the hover fill over the card, and with keyboard focus shown on it none either, its border pixel the focus fill over the card, with D69's ring 2 px outside; (5) the open list's card has a 2 px border in the `accent` (the pixels 0 and 1 inside its top edge) and its background at the pixel 2 inside |

**The made-up Omarchy-like themes** (S-8, S-10, S-11, S-14), every value made up (rule 10) and fed to the window as its tests feed a theme, never read from Omarchy's files: a dark and a light `colors.toml` with every key the app reads, a `muted` about 1.5:1 on the card, a `yellow` about 2.5:1 and an `accent` under 3:1 on the card, as some stock themes have (the assertions don't depend on these figures), with `muted`, the disabled blend and `foreground` at least 24 levels apart in some channel; and a `shell.toml` with `[controls]` at the template's alphas (`selected-border-width = 0`), `[hyprland]` (`active-border` a made-up single colour, `active-border-foreground` a made-up two-colour gradient with alphas), `[tooltip]` (`background-alpha` 0.9, `border = "hyprland.active-border-foreground"`), `[popups]` (`background-alpha` 1.0, `border = "hyprland.active-border"`, no `border-width`) and `[image-picker]` (`selected-border` a made-up colour other than the accent, at 1.0; `unselected-border` the foreground at 0.28).

**The third made-up Omarchy-like theme** (S-15, added 2026-12-02; made up too, rule 10): the dark `colors.toml` of S-11, and a `shell.toml` whose `[controls]` gives `normal-border-width = 2`, a made-up `hover-cursor-color` other than the `foreground`, a made-up `pressed-color` other than both, `hover-cursor-border-width = 0` and `focus-border-width = 0`, and every other key as the template; whose `[hyprland]` gives an `active-border` other than the accent and an `active-border-foreground` other than the foreground; whose `[tooltip]` has no `border` and `border-width = 3`; whose `[popups]` has neither `border` nor `border-width`; and which has no `[image-picker]`.

**S-15 after D71 to D73 (D74, 2026-12-07):** its checks and its third theme stand. That theme gives every `[controls]` key, `pressed-color` included, so D73's fallbacks don't show in it, and it writes its colours as `#RRGGBB` in quotes and its numbers bare, which the line reader of D71 reads as TOML did; its `[tooltip]` and `[popups]` have no `border`, so no reference is followed. D71 to D73 are pinned by unit tests of the tokens, below: `theme()` is a pure function of the two files, and S-10, S-11 and S-15 already prove that each `--ctl-*`, `--tip-*`, `--pop-*` and `--pick-*` token reaches the pixels.

| # | Picture | State | Asserts |
|---|---|---|---|
| S-16 | `not-available-local-dusk` | `GetState` refused, in a session logind reports active and local (`may_flip` true, the default; D75, 2026-12-07) | only the message shows; its heading is "OpenDeepCool isn't allowed in this session" and its text "The service refused this session. The journal says why."; the group's description is the two joined by ". " as today; both labels wrap at 40 characters (`max-width-chars`), as S-5's |

After the last change, one run (owner, 2026-11-22: one test run at the end of a UI batch): `cargo test -p odc-app --features weston-tests` and `cargo run -p odc-e2e -- --only app --require weston`.

### D65: the owner's rule (UIX-01 to -03, UIX-16)

- **No colour or alpha changes:** `--muted`, `--yellow`, `--accent`, the `[controls]` alphas and `--disabled` stay as they are; the own palettes `DARK` and `LIGHT` stay as they are.
- **Three comments**, exactly:
  - `crates/odc-app/src/app.css`, lines 56–58:

    ```css
    /* The disabled colour (design, D55, Task 63): a disabled control's text, and the heading and
       titles of a section that is off (the Default Theme while the system theme is followed). It is
       derived from --fg over --surface, so it is weaker than the live text in every theme, and weaker
       than --muted in OpenDeepCool's own; an Omarchy theme's --muted is its own (design, D65) and may
       be the fainter. */
    ```

  - `crates/odc-app/src/theme.rs`, lines 605–608:

    ```rust
    /// The share of the foreground in the disabled colour, over the card: 0.40 in a dark theme and
    /// 0.55 in a light one, which puts it at about the middle of the theme's own lightness range, so
    /// it is weaker than the live text and still text, and in OpenDeepCool's own themes weaker than
    /// `muted` too; an Omarchy theme's `muted` is its own and may be fainter
    /// (`docs/design/settings-app.md`, Answers decided on 2026-11-24, Task 63, D55; D65).
    ```

  - `crates/odc-app/src/theme/tests.rs`, lines 686–688:

    ```rust
    // The disabled colour (design, D55, Task 63): the foreground over the card, opaque, by 0.40
    // in a dark theme and 0.55 in a light one; the same derivation gives an Omarchy theme its
    // own, from its foreground and card. In OpenDeepCool's own themes, which this test checks, it
    // is weaker than muted and still text; an Omarchy theme's muted is its own (design, D65).
    ```

- **Acceptance:** the existing `the_disabled_colour_is_the_foreground_over_the_card` still pins D55's order for the own themes; the guard's checks pass.
- **A local check, not committed:** run `theme()` (with D58's and D66's changes) over the 23 stock `colors.toml` files, each with a `shell.toml` rendered from Omarchy's template for that theme the way `omarchy-theme-set-templates` renders it (`{{ foreground }}` and the like from the theme's colours; `[hyprland]`'s two keys from its `hyprland_active_border`, or else its `accent` and its `foreground`), and print for each theme: the problem lines; whether each token equals the theme's value as given (`--bg`, `--surface`, `--fg`, `--muted`, `--accent`, `--red`, `--yellow`, `--green`, `--selection`; the `[controls]` tokens at 0.04, 0.4, 0.08, 0.25, 0.08, 0.25, 0.18 and 0.22; `--tip-*` and `--pop-*` from `[tooltip]` and `[popups]`); and the 16 figures of Appendix B, from the code's own luminance, to two decimals. **Accept:** no problem lines; every token as given; each figure within 0.1 of Appendix B (a hand figure may sit a step off at a rounding edge). Where a figure differs, the code's wins: section 9 lists it with both values. It reads Omarchy's files, so it stays out of the repository (rules 12 and 14), and section 9 names themes only.
- **Mockups, the design, the spec:** done by the designer.

### D66: three of Omarchy's values (UIX-20, UIX-19)

- **(1) The inactive window.**
  - `crates/odc-app/src/window_style.rs`: `pub fn inactive_alpha(opacity: WindowOpacity) -> f64`, Opaque 1.0, Transparent **0.96**, Glassy 0.75, documented with Omarchy's `transparent_window` (`0.985 0.96`, `default/hypr/helpers.lua`, read 2026-12-01).
  - `crates/odc-app/src/theme.rs`, `root()`: four tokens, `--ground-backdrop` (`bg`), `--plate-backdrop` (`surface`), `--banner-error-backdrop` and `--banner-warn-backdrop` (the two tints), at `inactive_alpha(opacity)` with an Omarchy theme (`corners == None`) and at `alpha(opacity)` with the own theme, so they differ from the active tokens only in an Omarchy theme's Transparent. `:root` goes from 31 tokens to 42 with D58's seven.
  - `crates/odc-app/src/app.css`, after the banner rules:

```css
/* While the window isn't the active one, an Omarchy theme's Transparent is 0.96, Omarchy's own for
   its see-through windows (design, D66); the four tokens equal the active ones in every other case.
   The rules hang from the window's own :backdrop state, so they need nothing from its children. */
window:backdrop,
window.background:backdrop {
  background-color: var(--ground-backdrop);
}

window:backdrop .card {
  background-color: var(--plate-backdrop);
}

window:backdrop .banner.error {
  background-color: var(--banner-error-backdrop);
}

window:backdrop .banner.warn {
  background-color: var(--banner-warn-backdrop);
}
```

- **(2) A tooltip and the open list:** D58, revised, above.
- **(3) The missing `selection`:** `crates/odc-app/src/theme.rs` gains `const OMARCHY_SELECTION_ALPHA: f64 = 0.35;` (Omarchy's `selection-fill-alpha`, its template), used for an Omarchy theme without `selection` (`blend(accent, bg, OMARCHY_SELECTION_ALPHA)`, line 290); `SELECTION_ALPHA`, 0.25, stays for the own theme; both doc comments say which.
- **Tests:** `the_window_style_follows_the_design_s_tables` gains the four tokens: with the own theme equal to the active ones in each mode (0.985 in Transparent), with an Omarchy theme 1, 0.96 and 0.75; the stylesheet test checks the four `:backdrop` rules and that they use only the four tokens; the missing-`selection` test expects the theme's accent at 0.35 over its background; weston S-14.

### D67: the chosen state under an Omarchy theme (UIX-21; the owner's answer to Q-UIX-4; revised 2026-12-02, UIX-23 and UIX-24)

- **The revision of 2026-12-02** (Sub-phase 8's CRV-05 and CRV-04), on top of what `526e532` and `f54617e` built: (1) the chosen tile's frame is **3 px**, Omarchy's picture picker's own width: a new token `--pick-ring` gives the inset ring's spread (it was 1 px); (2) a missing `[image-picker]` key takes **Omarchy's own default** (the foreground at 0.28 for the unchosen border, the accent at 1.0 for the chosen one), where it took `[controls]`' normal border. Nothing else in D67 changes, and the text below reads as revised.
- **The look, under an Omarchy theme only** (the window class `omarchy`):
  - **a tile at rest:** the border `--pick-unselected` (`[image-picker]` `unselected-border` × `unselected-border-alpha`: the theme's `foreground` at 0.28 in Omarchy's template), at the normal width; its fills and its hover and focus borders stay `[controls]`';
  - **the chosen tile:** the normal fill (`--ctl-normal-fill`, not the selected fill) and a **3 px** frame, the picker's own width, in `--pick-selected` (`selected-border` × `selected-border-alpha`: the accent at 1.0 in the template): its border at the normal width plus an inset ring of `--pick-ring`, 3 px less the widest side of the normal width and at least 0 (2 px with the template's 1 px), so nothing moves (the technique of D53); unchanged under hover, focus and press. The ring stays within GTK's 3 px padding of a flow box child (GTK 4.24.1's Default theme), 1 px clear of the picture and caption;
  - **a chosen toggle** (Rotation, Temperature unit): the selected fill (`--ctl-selected-fill`) and the border `--ctl-selected-border` (alpha 0 in the template: no border), at the normal width, with `background-clip: border-box` so the fill reaches its edge;
  - **unchanged:** an unavailable tile (D55: the normal fill, `--line`, `--disabled`); a disabled chosen toggle (D55's 1 px `--disabled` frame on the normal fill, which outranks the rule below; it shows in the Default Theme section, disabled while the Omarchy theme is followed); the keyboard focus ring (the 2 px `--accent` outline, 2 px outside the box); the gear's pressed state (its fill, no border).
- **Why the chosen toggle stays clear beside the others:** it differs from its neighbours by two signals at once, its fill (1.22 to 1.41:1 from theirs in the stock themes worked: catppuccin-latte and rose-pine 1.22, everforest and gruvbox 1.35, white 1.37, nord 1.41) and the outline it lacks while they keep theirs (1.8 to 3.8:1 on the card, Appendix B pair 13); with D59 each neighbour keeps its four borders, so the group stays a row of separate toggles. These are the theme's own signals for a chosen control, which the app doesn't strengthen (D65); the toggle's accessible state is "checked".
- **OpenDeepCool's own themes:** no change, and the class `omarchy` is never set with them.
- **`crates/odc-app/src/theme.rs`:**
  - `[image-picker]` is read as D58 reads `[tooltip]`: one problem line for a missing section, one for each missing or rejected key, a `hyprland.<key>` value looked up once, a colour's own alpha multiplied by its `*-alpha`. `selected-border` × `selected-border-alpha` gives `--pick-selected`, and `unselected-border` × `unselected-border-alpha` gives `--pick-unselected`. **Missing** (revised 2026-12-02, as Omarchy's `Color.qml`, `imagePicker`): `selected-border` takes this theme's `accent`, `selected-border-alpha` 1.0, `unselected-border` its `foreground`, `unselected-border-alpha` 0.28, each key on its own (a given colour with no alpha takes 0.28).
  - `--pick-ring` (new in the revision) is `max(0, 3 − w)` px, where w is the widest side of the normal width as read (`normal-border-width` and its per-side keys): 2 px with Omarchy's template, 1 px for a 2 px border, none from 3 px up. The own themes write 2 px, which no rule uses.
  - `[controls]` `selected-border-width` is read with the reader's `widths` (its four sides and per-side keys, 0 to 16 px, decisions log D30). `--ctl-selected-border` is `selected-border` × `selected-border-alpha` (and the colour's own alpha) when any side is above 0, and the same colour at alpha 0 when every side is 0. **Missing:** `selected-border-width` reads as 0 (Omarchy's template, and the owner's "no border"), with a problem line; `selected-border` takes this theme's `foreground` and `selected-border-alpha` 1.0 (decisions log D32).
  - The own themes write `--pick-selected` = the accent, `--pick-unselected` = `--ctl-normal-border`'s value and `--ctl-selected-border` = the accent; no rule uses them there.
  - `root()` writes the four tokens, `--pick-ring` included since the revision: `:root` has 47 with D70's `--tip-border-width`.
- **`crates/odc-app/src/ui/window/follow.rs`** (`set_theme`, lines 202–206): the list of window classes gains `("omarchy", tokens.corners.is_none())`. An Omarchy theme is the one source whose tokens carry no corners of the app's own, so the class is on exactly while an Omarchy theme is in use (the first source of the design's "Which theme is used"), and a theme switch updates it with `glassy`, `own-corners` and `own-light`.
- **`crates/odc-app/src/app.css`**, after the `own-light` rules:

```css
/* An Omarchy theme draws a chosen tile as Omarchy's picture picker frames a chosen picture, and a
   chosen toggle as Omarchy's controls show a chosen state (design, D67; the owner, 2026-12-01).
   The window class `omarchy` is set only while an Omarchy theme is followed, so OpenDeepCool's own
   themes keep the rules above. A tile at rest has the picker's unselected border; a chosen tile
   keeps the normal fill and is framed 3 px, the picker's width, in its selected border (its border
   and an inset ring of --pick-ring, so nothing moves); a chosen toggle keeps the selected fill and takes the theme's
   selected border, none in Omarchy's template, its fill reaching its edge. A disabled one keeps
   D55's look: `.linked button:checked:disabled` outranks the toggle's rule. */
window.omarchy flowboxchild.tile {
  border-color: var(--pick-unselected);
}

window.omarchy flowboxchild.tile:hover {
  border-color: var(--ctl-hover-border);
}

window.omarchy flowboxchild.tile:focus-visible {
  border-color: var(--ctl-focus-border);
}

window.omarchy flowboxchild.tile.selected {
  background-color: var(--ctl-normal-fill);
  border-color: var(--pick-selected);
  box-shadow: inset 0 0 0 var(--pick-ring) var(--pick-selected);
}

window.omarchy flowboxchild.tile:disabled {
  border-color: var(--line);
  box-shadow: none;
}

window.omarchy button:checked {
  border-color: var(--ctl-selected-border);
  background-clip: border-box;
}
```

- **Tests (unit, `theme/tests.rs` and the class's test):** (1) the fixture `SHELL` gains a made-up `[image-picker]` and keeps `selected-border-width = 0`: `--pick-selected` and `--pick-unselected` are its values as given, and `--ctl-selected-border` is `selected-border` at alpha 0; (2) with `selected-border-width = 1`, and with `"0 0 2 0"`, `--ctl-selected-border` is `selected-border` × `selected-border-alpha`; (3) a missing `[image-picker]` gives one problem line, `--pick-unselected` the theme's foreground at 0.28 and `--pick-selected` its accent at 1 (since the revision; the first version expected `--ctl-normal-border`); a given `unselected-border` with no alpha takes 0.28; each missing key is named; a missing `selected-border-width` reads as 0 and is named; (4) the own themes write the accent, the normal border, 2 px and the accent; (5) the stylesheet test: the `window.omarchy` rules use only tokens, the chosen tile's inset ring `var(--pick-ring)`; (6) a window test: under a made-up Omarchy-like theme the window has the class `omarchy` and neither `own-corners` nor `own-light`, and under Dusk and Snowday it hasn't `omarchy`; (7) `--pick-ring` is `2px` for a normal width of 1, `1px` for 2, `0px` for 3 and for `"1 3 1 1"`. Whether GTK takes a variable as a `box-shadow` length is **unverified** (it takes one as its colour, as built); if it doesn't, `root()` writes the whole shadow as one token instead.
- **Acceptance (weston),** in S-11's two made-up Omarchy-like themes, whose picker frame is a colour other than the accent so the frame and the focus ring can be told apart:
  - **Display page** (S-1's state, mode 9 saved): (1) an unchosen tile's border pixel, the middle of its top edge, is `unselected-border` × its alpha over the tile's own fill (`normal-color` × `normal-fill-alpha`), and that over the ground (±2 per channel): GTK paints a tile's fill under its border; (2) the chosen tile's border pixel and the pixels 1 and 2 px inside it are `selected-border` × its alpha (±2), and the pixel 3 px inside it is the tile's fill (±2): a 3 px frame (revised 2026-12-02; on the first D67's 2 px the pixel 2 px inside is the fill, so (2) fails before the revision); (3) the chosen tile's fill, 3 px inside its frame and away from the picture and caption, equals the unchosen tile's at the same place (±1 in each channel); (4) both tiles' boxes are the same size (±0 px); (5) with focus visible on the chosen tile, the pixel 2 px outside its box, half way along its top, is the `accent` (±2), and (2) holds.
  - **Configuration page,** the Rotation group with 0° chosen: (6) the chosen toggle's pixel half way between its label and its top edge, and its border pixel at the middle of its top edge, are both `selected-color` × `selected-fill-alpha` over the card (±2): a fill to the edge and no outline; (7) the next toggle's fill is `normal-color` × `normal-fill-alpha` over the card, and its border pixel `normal-border` × `normal-border-alpha` over that fill (±2): GTK paints a toggle's fill under its border; (8) the toggles are equally tall and the group is as wide as in Dusk with the same font and border width (±0 px); (9) with focus visible on the chosen toggle, the pixel 2 px outside its box is the `accent` (±2); (10) the disabled Default Theme section: the saved Appearance toggle's border pixel is `--disabled` (D55) and its middle pixel the normal fill over the card (±2).
  - **The made-up light theme:** (1), (2), (3), (6) and (7).
  - **Dusk and Snowday, unchanged** (S-1 and S-2): the chosen tile's border pixel is `--accent` (Dusk with the selected fill; Snowday the 2 px frame on `--plate`), the chosen Rotation toggle's border pixel `--accent`, and the window has no class `omarchy`.
  - **AT-SPI:** nothing changes; the existing scenarios still find the chosen tile selected and the chosen toggle checked.
- **The picker's fallbacks and a wider normal border** are checked in S-15 (with D70).
- **Mockups:** done by the designer (`mockups-src/app.css`: the sample Omarchy theme's `--pick-selected` and `--a-pick-unselected`, and its tile and toggle rules under `:root[data-theme="omarchy"]`; since the revision, the chosen tile's inset ring is 2 px, a 3 px frame over the sample's 1 px border). No state in `tools/mockups/src/lib.rs` changes: the pages that show the sample theme show the new look. Regenerate.

### D68: titles on the control's text (UIX-15; the owner's answer to Q-UIX-2)

- **The rows:** Appearance, Window Opacity and Window Corners (the Theme card's Default Theme, titles at 0.83 em), Rotation, Temperature unit and GPU (the Display card, titles at 1 em). **Not:** Use system theme, Peak dots and Start at boot (switches), Bar fall and Peak fall (scales), which keep D28's top alignment.
- **The method:** each of the six titles is paired with the control's text-bearing widget in a `GtkSizeGroup` of mode vertical. The title's label becomes as tall as the control (34 px with a 1 px border), and its `yalign`, 0.5 by GTK's default, centres its line on the control's text line. With a 1 em title the two baselines meet. With a 0.83 em title the two lines' centres meet and the baselines stay under a pixel apart. **Not baseline alignment:** GTK's `GtkDropDown` template sets no baseline alignment on its button's children, so a dropdown reports no baseline (GTK's source, read 2026-12-01), and the GPU row would stay as it is. **Not a fixed margin:** the offset depends on the font size, GTK's padding and the theme's border width (0 to 16 px under Omarchy).
- **The offsets, for reference** (by hand, with a line about 1.2 times the font size; the size group computes the exact ones, the same in Dusk, Snowday and an Omarchy theme with a 1 px border):

  | System font | A 1 em title (Rotation, Temperature unit, GPU) | A 0.83 em title (Appearance, Window Opacity, Window Corners) |
  |---|---|---|
  | 12 px | about 10 px lower | about 11 px lower |
  | 14 px | about 8.5 px lower | about 10 px lower |
  | 16 px | about 7.5 px lower | about 9 px lower |

- **`crates/odc-app/src/ui/config_page.rs`, `row()`:** a new parameter, the widget whose text the title lines up with, `text: Option<&gtk::Widget>`. When it is `Some(w)`: `title.set_wrap(false)` (GTK: "size groups don't interact well with widgets that trade height for width"; the six titles are one or two short words), then `let heights = gtk::SizeGroup::new(gtk::SizeGroupMode::Vertical); heights.add_widget(&title); heights.add_widget(w);` (each widget keeps a reference to its group, so the local can go). The label block and the control stay `valign` start, and the title keeps GTK's `yalign`. The calls:
  - Appearance: `dark_or_light`;
  - Window Opacity: `opacity_box`;
  - Window Corners: `corners_box`;
  - Rotation: `toggles`;
  - Temperature unit: `unit_toggles`;
  - GPU: `gpu.widget()`, the `GtkDropDown`, not `gpu_box`;
  - Use system theme, Peak dots, Bar fall and Peak fall: `None`.
  `startup.rs` builds the Start at boot row itself and doesn't change.
- **What moves:** the six titles (by the offsets above); the GPU row's hint, which starts under the taller title, 16 px lower; the GPU row's height, 11 px, from 55 to 66 px. Nothing else. (Measured on 2026-12-02 in the window tests' headless weston, where the page went from 742 × 844 to 742 × 855 px; the hand figures were about 19 px and up to about 8 px: section 9.)
- **Acceptance (weston):**
  - (1) Dusk and Snowday, Configuration page, two GPUs (S-2's state): for each of the six rows, the title label's bounds against its row (`compute_bounds`) have the y and the height of the control's, the `GtkDropDown`'s in the GPU row (±0 px).
  - (2) Dusk and Snowday: the lowest pixel row of ink is the same (±1 px) for "Rotation" and "0°", and for "GPU" and the dropdown's "Automatic" (letters without descenders: the baselines meet).
  - (3) Under a made-up Omarchy-like theme with `normal-border-width = 3`: (1) holds for Rotation, so the title follows a thicker border.
  - (4) The switch and scale rows don't move: Peak dots' title top equals its switch's top, and Bar fall's equals its scale's top (±0 px), as D28.
  - (5) The page is as wide as before (±0 px) and grows by the GPU row's growth alone: every other row keeps its height (±0 px), and the page's growth equals the GPU row's (±0 px), 11 px in the tests' weston (the page 742 × 844 to 742 × 855 px, the row 55 to 66 px). The first text's bound, "no taller than before plus 10 px", came from the hand figure (up to about 8 px); the measured 11 px is the size group's exact growth and is intended (2026-12-02).
- **AT-SPI:** nothing changes (names, roles, order); the existing scenarios pass.
- **Mockups:** done by the designer (`mockups-src/app.css`: `.row.text { align-items: baseline; }`; `app.js`: the six rows take the class `text`). The browser aligns the two first baselines, the app their centred lines, the same line within a pixel. No state in `tools/mockups/src/lib.rs` changes. Regenerate.

### D69: the focus ring on the focused control alone (UIX-22)

- **The rule:** the 2 px `--accent` ring is drawn on the focused control alone, never on a box around it. Its width (2 px), its offset (2 px outside the control's box) and its colour don't change: `--accent`, which under an Omarchy theme is the theme's own accent (D65) and in Dusk and Snowday their own.
- **`crates/odc-app/src/app.css`, line 219:** the selector becomes `:focus:focus-visible`, with its comment:

```css
/* Keyboard focus is always visible, whatever the theme's focus alphas (WCAG 2.4.7), and only on the
   focused control (design, D69): GTK gives :focus-visible to the focus widget and to every widget
   above it, and :focus to the focus widget alone, so the ring asks for both, as GTK's own theme
   writes its rings. */
:focus:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
```

- **Why that selector,** from GTK 4.24.1's source: `gtk_window_set_focus_visible` sets `GTK_STATE_FLAG_FOCUS_VISIBLE` (`:focus-visible`) on the focus widget and on each ancestor up to the window, and `synthesize_focus_change_events` sets `GTK_STATE_FLAG_FOCUSED` (`:focus`) on the new focus widget alone, its ancestors taking `FOCUS_WITHIN` and `FOCUS_VISIBLE` (`gtkwindow.c`). Only `INSENSITIVE` and `BACKDROP` pass down to children (`GTK_STATE_FLAGS_DO_SET_PROPAGATE`, `gtkwidget.c`), so the focused control's own label or image has neither flag. GTK's Default theme rings its widgets the same way: its `focus-ring` mixin (`_drawing.scss`) draws on `&:focus:focus-visible` (`$focus-state: 'focus:focus-visible'`). The rule's weight rises from one pseudo-class to two; the only other rule that sets an outline is `scale > trough { outline-style: none; }` (D57), on another node, so nothing else changes.
- **The other `:focus-visible` rules stay as they are:** `button:focus-visible`, `dropdown > button:focus-visible` and `flowboxchild.tile:focus-visible` (lines 90–92), Snowday's tile (153), the Omarchy tile (198) and the icon button (242). They set a fill or a border, never an outline, so they can't draw a ring on anything. And they only ever match the focused control: no button or tile in the app holds a focusable widget (a toggle holds a label, an icon button an image, a tile its picture and its labels, and the box in the dropdown's button has `can-focus` 0 in GTK's template). With `:focus` added they would outweigh `button:checked`, `flowboxchild.tile.selected` and the `own-light` and `omarchy` `.selected` rules, and a focused chosen toggle or tile would lose its look: not done.
- **The mockups** (`mockups-src/app.css`, lines 114, 135 and 173) don't change: in a browser `:focus-visible` "applies while an element matches the `:focus` pseudo-class" (MDN), so the mockups already draw the one ring the app now draws, and lines 135 and 173 set fills or borders only. D69 needs no regeneration.
- **Acceptance:** with keyboard focus shown on a control, (a) the control has its ring, as before; (b) no box that holds it has one: not the linked group, the row, the card or group, the flow box, the row of groups, the page's content or its scrolled area; (c) the ring is the theme's accent, in the own themes and under an Omarchy theme.
- **The check (weston),** in S-9 (Dusk and Snowday: a tile on the Display page; a Rotation toggle that isn't the group's first, the Peak dots switch and the Bar fall scale on the Configuration page) and in S-11 (both made-up Omarchy-like themes: the chosen tile; the chosen Rotation toggle). Render the window twice with the control focused, with focus hidden (`set_focus_visible(false)`) and shown (`true`); the second render is the saved picture. Then:
  - (1) the pixel 2 px outside the focused control's box, half way along its top, is the accent in the shown render (±2 per channel) and isn't in the hidden one;
  - (2) for each ancestor of the focused control, from its parent up to the page's scrolled area, the pixel 3 px outside the ancestor's box (`compute_bounds` against the window), at the middle of each of its four sides, is the same in both renders (±2 per channel). A point within 4 px of the focused control's box, or outside the window, is skipped. A ring 2 px wide at a 2 px offset covers the band 2 to 4 px outside a box, so a ring on any ancestor fails (2). Whether GTK's own theme changes anything else on those boxes when focus becomes visible is **unverified**; the implementer's local try with `:focus:focus-visible` saw only the focused control's ring. If (2) finds a change that isn't the app's ring, section 9 records it and the design decides.
- **It fails before the fix:** run (2) once with the old `:focus-visible` rule put back: it must fail on the row, the card or group and the scrolled area (the rings the pictures show), then pass with `:focus:focus-visible`.
- **AT-SPI:** nothing changes; focus moves, names and the Tab order are as before.

### D70: the rest of what Omarchy's shell reads in `shell.toml` (UIX-24)

- **Colours, under D12** (as the theme gives them; where it gives none, as Omarchy's own shell falls back for the keys of D58 and D67, while decisions log D32's fallbacks stand until the owner answers Q-UIX-5; **answered on 2026-12-04, plan D14: D73 replaces D32's under an Omarchy theme**):
  - **The pressed fill:** when the theme gives `[controls]` `pressed-color`, `--ctl-pressed-fill` is that colour × `pressed-fill-alpha` (with the colour's own alpha, read as every `[controls]` colour): D12 supersedes there decisions log D32's "The pressed fill uses `normal-color`". **Without a `pressed-color`** it stays `normal-color` × `pressed-fill-alpha`, as D32 chose, until the owner answers Q-UIX-5, whose option is Omarchy's own fallback, the hover colour (`Style.qml`: `styleString("pressed-color", hoverColorToken)`); D12 doesn't choose between two of the theme's own colours (corrected 2026-12-02 at the orchestrator's check). **Since D73 (2026-12-07), without a `pressed-color` it is the hover colour × `pressed-fill-alpha`.** Omarchy's template writes no `pressed-color`, so a missing one is no problem line.
  - **A missing `[popups]` `border`** is the theme's `accent`, and **a missing `[tooltip]` `border`** its `foreground`, Omarchy's defaults (`Color.qml`), at the key's `border-alpha`; D58 took `[hyprland] active-border` and `active-border-foreground`. A `hyprland.<key>` value a theme gives is still resolved, as D58 does. Both keys are in Omarchy's template, so a missing one keeps its problem line.
- **Widths, under D13,** which leaves them outside D12, so they are the design's:
  - **A part's width is followed,** since it moves nothing. The tooltip's `[tooltip]` `border-width` is read with the reader's `widths` (four sides, and the per-side keys `border-width-top` and so on, 0 to 16 px, decisions log D30) into a new token, `--tip-border-width`. Without one, each side is the normal width's and at least 1 px, as Omarchy's button tooltips (`Ui/Button.qml:83`, `Math.max(1, Style.normalBorderWidth)`). **A `[popups]` without `border-width`** takes the normal width as read, its four sides, as Omarchy's dropdowns (`Ui/Dropdown.qml:30`). Both were 1 px. Omarchy's template writes neither, so neither missing one is a problem line.
  - **A state's width is followed as on or off,** as D67 does for the chosen state. `hover-cursor-border-width` and `focus-border-width` are read with the reader's `widths`. When every side is 0, that state's border token (`--ctl-hover-border`, `--ctl-focus-border`) is written at alpha 0, so the state draws no border, at the normal width, and nothing moves. Any other width changes nothing. Missing: hover takes the normal width and focus the hover width, Omarchy's chain (`Style.qml`), each with a problem line, as `[controls]`' other keys.
  - **Not followed, and why:** a state's width other than 0. GTK counts a border's width in the control's box, so a width that changed on hover or focus would resize the control and move it and its neighbours, which the app never does on hover or focus (D53, D67). Omarchy draws its borders inside its controls' rectangles, which a GTK border can't do. Its documented 0 ("Set a state's border width to 0 to drop that border", `Style.qml`) is kept, as alpha 0.
- **`crates/odc-app/src/app.css`:** the tooltip's rule takes the width token; nothing else in the stylesheet changes, as D70's other changes are the tokens' values:

```css
tooltip,
tooltip.background {
  background-color: var(--tip-bg);
  background-clip: border-box;
  color: var(--tip-fg);
  border-style: solid;
  border-width: var(--tip-border-width);
  border-color: var(--tip-border);
  border-radius: var(--radius-box);
}
```

- **OpenDeepCool's own themes:** unchanged: `--tip-border-width` 1 px, the pressed fill in their foreground, their hover and focus borders as before.
- **Tests (unit, `theme/tests.rs`):** (1) a `pressed-color` makes `--ctl-pressed-fill` that colour × `pressed-fill-alpha`; without one, `normal-color` × the alpha (decisions log D32, until Q-UIX-5; **since D73, 2026-12-07: `hover-cursor-color` × the alpha**, the test's expectation flipped), with a `hover-cursor-color` other than `normal-color` in the fixture so the two can't be confused, and no problem line; (2) `hover-cursor-border-width = 0` writes `--ctl-hover-border` at alpha 0 and, with `focus-border-width` missing, `--ctl-focus-border` at alpha 0 too; `focus-border-width = 0` alone only the focus border; `"0 1 0 0"` neither; a missing hover width over a normal width of 0, alpha 0; (3) `[tooltip]` `border-width` as a number, a four-sides string and a per-side key gives `--tip-border-width` as given; without one, the normal width and at least 1 px per side (`1px` for a normal width of 1, `2px` for 2, `1px` for 0), and no problem line; (4) a `[popups]` without `border-width` gives `--pop-border-width` equal to `--ctl-normal-border-width`; (5) a `[popups]` and a `[tooltip]` without `border`, with `[hyprland]` present, give `--pop-border` the accent at `border-alpha` and `--tip-border` the foreground; (6) the fixture `SHELL` gives no problem line, and the own themes' `:root` gains `--tip-border-width: 1px` and keeps every other value; (7) the stylesheet test: the tooltip's width is `var(--tip-border-width)`.
- **Acceptance (weston):** S-15, each of its checks failing before the change it proves: (1) and (2) D67's revision; (3) the pressed fill, which was the foreground's; (4) no hover or focus outline, which were the hover and focus borders; (5) the list card's 2 px accent border, which was 1 px in the `[hyprland]` colour. The tooltip's pixels stay **unverified**, as no check hovers; its width is pinned by the unit and stylesheet tests.
- **Mockups:** no change: the sample Omarchy theme follows Omarchy's template, where every value D70 touches is as before.

### Sub-phase 9 (2026-12-07): D71 to D75, after the owner's answers of 2026-12-04 (plan D14)

The design's rows D71 to D75 and its section "Answers decided on 2026-12-07, the colour forms, the fallbacks and a refusal's words" hold the exact forms, the line reader's grammar, the fallbacks with their problem lines, the words and the sources. Everything below is under an Omarchy theme only: **OpenDeepCool's own themes and `colors.toml` change in nothing.** Every made-up value in a test is made up (rule 10). **Order:** D71 and D72 in one commit (the reader and the references can't be built apart: references need the whole file), D73 in a second, D75 in a third; the design's and this report's text in their own `docs:` commit, before the code (AGENTS.md: a UI change updates the design first). Each commit with its tests.

#### D71: the colour forms, and the file read line by line (UIX-25; Q-CRV-1)

- **`crates/odc-app/src/theme.rs`:**
  1. **The line reader** replaces `shell_table`'s `str::parse::<toml::Table>`: a map from `section.key` to the value, keeping the order in which each `section.key` first appears, a repeated one taking its later value in place (D73's `[style]` needs that order). Each value keeps its kind: **quoted** (the text between the quotes), **number**, **list** (two to four numbers) or **word**, so an alpha written in quotes can still be refused (P10-05) and a problem line can show the value as written. The grammar is the design's table, Omarchy's `parseShell`: each line trimmed of JavaScript's `\s` (a byte-order mark included); `#…` and empty lines skipped; `[name]` with `[A-Za-z0-9_-]+`; `key = "…"` or `'…'` with one or more characters that aren't quotes, either quote opening or closing; `-?\d+(\.\d+)?`; two to four of those separated by white space; `[A-Za-z][A-Za-z0-9_-]*`; an optional `\s*#…` after any value; ASCII digits only; any other line, and a key before the first section, skipped. A quoted text of white space alone is missing. A section counts as present when the file gives at least one key in it.
  2. **One colour reader for every `shell.toml` colour key** (`[controls]` colours and borders; `[tooltip]` and `[popups]` `background`, `text`, `border`; `[image-picker]` `selected-border`, `unselected-border`), returning a colour or why not (refused, a loop, more than 16 references): the value's first part that isn't an angle (`-?\d+(\.\d+)?deg`), trimmed; then a reference (D72); then the roles, lowercased (`foreground` and `text` the theme's `foreground`, `accent`, `urgent` the theme's `red`, `muted`, `background`, each opaque; `transparent` black at 0); then the literals of the design's table: `#RGB`, `#RRGGBB`, `#RRGGBBAA`, `rgb(`six hex`)` and `rgba(`eight hex`)` with `rgb`/`rgba` in any case, decimal `rgb(r,g,b)` and `rgba(r,g,b,a)` (`[0-9]+` channels, read without overflow and 255 when more; an alpha that is a decimal number, `[0-9]*\.?[0-9]*` with at least one digit, 1 when more; no spaces), `0x` with eight hex digits, AARRGGBB. A value that is a number, a list or a quoted number is no colour. **`parse_colour` stays as it is for `colors.toml`.**
  3. **Alphas** unchanged: a number from 0 to 1, given bare; a quoted one, a word or a list refused (P10-05; Q-UIX-6 (b); since the owner's answer of 2026-12-15, D77 below: a quoted one read as a number, one outside 0 to 1 clamped). **Widths** unchanged in range (each 0 to 16 px): a bare number, a bare list, or a quoted text of one to four numbers; a per-side key a bare number.
  4. **Problem lines:** today's forms; ‹value› is the value as the file gives it, a quoted one in double quotes (`"#12"`), on one line, cut to 40 characters. "shell.toml: not TOML (…); the default controls are used" goes: every file is read.
  5. **The module's doc** (its first lines, which list P10-05's forms) lists D71's, and names D71 to D73.
- **Tests (unit, `theme/tests.rs`)**, each form in **`[controls]` `normal-color` with `normal-fill-alpha = 1.0`** (token `--ctl-normal-fill`) and in **`[popups]` `background` with `background-alpha = 1.0`** (token `--pop-bg`), so the token is the parsed colour with its own alpha; each compares the `Rgba` exactly, and the `:root` holds only numbers (no theme text):
  - **F1** `"#1a2"` and `"#1A2"` → `#11aa22`, alpha 1. **F2** `"#123456"`. **F3** `"#12345680"` → `#123456`, alpha 128/255. **F4** `"rgb(123456)"`, `"RGB(123456)"` → `#123456`. **F5** `"rgba(12345680)"`, `"Rgba(12345680)"` → `#123456` at 128/255. **F6** `"rgb(18,52,86)"` and `"rgb(018,052,086)"` → `#123456`; `"rgb(300,0,0)"` → `#ff0000`; a channel of 30 digits → 255. **F7** `"rgba(18,52,86,0.5)"` → `#123456` at 0.5; `"rgba(18,52,86,2)"` → at 1; `"rgba(18,52,86,.5)"` → at 0.5; `"rgba(18,52,86,1.)"` → at 1. **F8** `"0x80123456"` → `#123456` at 128/255; `"0x80ABCDEF"` → `#abcdef` at 128/255. **F9** `foreground`, `text`, `accent`, `urgent` (the fixture's `red`), `muted`, `background`, each quoted; `"Accent"`, `" accent "`, and `accent` bare → the accent. **F10** `"transparent"`, `"TRANSPARENT"` → black at 0. **F11** `"rgba(33ccffee) rgba(00ff99ee) 45deg"` → `#33ccff` at 238/255; `"45deg #123456"` → `#123456`; `"-22.5deg accent"` → the accent; `"#123456 banana"` → `#123456`; `"  #123456   45deg "` → `#123456`.
  - **Refused**, each with the key's fallback and its line (``shell.toml: `normal-color` = "#12" isn't accepted; the theme's foreground is used``, ``shell.toml: `popups.background` = "#12" isn't accepted; the theme's background is used``): **R1** `#12`, `#1234`, `#12345`, `#1234567`, `#123456789`, `#12345g`. **R2** `rgb(12345)`, `rgb(1234567)`, `rgba(123456)`, `rgba(1234567890)`. **R3** `rgb(18, 52, 86)`, `rgb(18,52)`, `rgb(18,52,86,1)`, `rgba(18,52,86)`, `rgb(-1,0,0)`, `rgb(1.5,0,0)`, `rgba(18,52,86,x)`, `rgba(18,52,86,0.5.5)`, `rgba(18,52,86,.)`. **R4** `0X80123456`, `0x123456`, `0x8012345`. **R5** `red`, `white`, `hsl(0,0%,0%)`, `banana`, `45deg 90deg`; `normal-color = 5` (a number). **R6** P10-05's injected text, kept: `"#123456;}"`, `"accent; color: red"`, `"rgb(1,2,3);"`, each refused, and the `:root` holding none of it.
  - **The syntax:** **S1** `normal-color = #123456` (unquoted) is skipped: the key is missing, with its missing line, and the file's other keys are read. **S2** a file with `normal-color = accent` and `normal-border-width = 1 2` (TOML refuses both) gives no "not TOML" line, the accent, and the widths 1, 2, 1 and 2 px (top, right, bottom, left). **S3** `normal-color = ""` and `normal-color = "   "` are missing. **S4** a key before the first section is ignored. **S5** a key given twice takes its later line; a section given twice adds to the first (`[controls]`, `[popups]`, `[controls]` again, each key read). **S6** a `# comment` after a quoted value, a number, a word and a section line is ignored. **S7** `'#123456'` and `"#123456'` are read. **S8** `normal-border-width = 1 2 3 4` → 1, 2, 3 and 4 px; `= 1 2 3 4 5` skipped (missing). **S9** `normal-fill-alpha = "0.5"` is refused, with its line (P10-05; since 2026-12-15 it reads 0.5 with no line, D77's B6). **S10** `[Controls]` isn't `[controls]`: "no [controls]" when it is the only one. **S11** (property test) any text, any lines, never panics, and every problem line has one of the known forms. **S12** a byte-order mark before `[controls]`: the section is read. **S13** `[a.b]` and `[[a]]` lines are skipped and the keys after them stay in the section before. **S14** `\r\n` line ends are read. **S15** `normal-fill-alpha` = `.5`, `+0.5` or `1e-1` is skipped: missing, Omarchy's 0.04 with its line.
- **Acceptance:** the tests above; the existing theme tests, with the "not TOML" test changed to a file the line reader reads (S2); `common::faint`'s no-problem-line check still passing on the faint shells and on `FALLBACK_SHELL` (all their lines are within the grammar).

#### D72: references and how a chain ends (UIX-25; Q-CRV-1)

- **`theme.rs`:** the colour reader's reference step: the part, trimmed and lowercased, looked up as a `section.key` of the whole file (sections and keys as written); found, its value is read again by the same steps; the colour's alpha is the one the reading key always takes (its `-alpha` key, or in `[controls]` its state's fill or border alpha), never the named key's. The chain keeps the keys it has followed, starting with the key being read. **It ends with the key's fallback and a line** when a part names a key already followed (``… = ‹value› isn't accepted: its references loop; ‹fallback› is used``), when a part names no key and is no role and no colour, or a followed value is no colour (the usual line), and when it would follow a 17th reference (``… isn't accepted: more than 16 references; ‹fallback› is used``). `Section::resolve`'s one `hyprland.` hop and `Section`'s `hyprland` table go: a `hyprland.` reference is a reference like any other. Only colour keys follow references.
- **Tests (unit):** **C1** `[popups] border = "a.b"`, `[a] b = "a.c"`, `c = "#123456"` → `--pop-border` `#123456` at `border-alpha`; with `c = "accent"` → the accent. **C2** `[controls] normal-color = "hyprland.active-border"` with a gradient there → its first colour × `normal-fill-alpha` (since 2026-12-15 its first colour at `normal-fill-alpha` alone, a fill's alpha replacing the colour's own: D76's A6). **C3** `"Palette.Card"` with `[palette] card = "#123456"` → `#123456`; with only `[Palette] Card = "#123456"` → refused (the lookup is lowercased, the file's names aren't). **C4** `[a] b = "a.c"`, `c = "a.b"`, `[popups] border = "a.b"` → the accent, with the loop line. **C5** `[popups] border = "popups.border"` → the loop line. **C6** 16 references (`[popups] border = "c.k1"`, `[c] k1 = "c.k2"` … `k15 = "c.k16"`, `k16 = "#123456"`) → `#123456`; 17 (`k16 = "c.k17"`, `k17 = "#123456"`) → the accent, with the "more than 16 references" line. **C7** `border = "a.zzz"` → the accent, with the usual line. **C8** `border = "45deg a.b"` with `[a] b = "#123456"` → `#123456`; a target that is a gradient → its first colour. **C9** `border = "controls.normal-fill-alpha"` (a number) → refused. **C10** `[popups] border = "a.b"`, `border-alpha = 0.5`, `[a] b = "#123456"`, `b-alpha = 0.1` → `#123456` at 0.5. **C11** an alpha or a width written as a reference is refused, not followed. **C12** `border = hyprland.active-border` without quotes is skipped: missing.
- **Acceptance:** the tests above; S-8, S-10, S-11 and S-15 unchanged (their themes use the template's `hyprland.` references, followed as before).

#### D73: the `[controls]` fallbacks (UIX-24; Q-UIX-5)

- **`theme.rs`, `controls()`:** the section is `[controls]` and `[style]` read as one, in the file's key order, a later key overwriting an earlier one of the same name (the design's rule). Missing or refused, each key takes the design's D73 table: `normal-color`, `hover-cursor-color`, `selected-color` the theme's foreground; `pressed-color` the hover colour as resolved (`Reader::optional_colour`'s stand-in becomes `` `hover-cursor-color` ``); `focus-color` the hover colour, and its words `hover`, `hover-cursor`, `inherit` (trimmed, any case) the hover colour with no line; `normal-border` the normal colour, `hover-cursor-border` the hover colour, `focus-border` the focus colour, `selected-border` the selected colour; the alphas **0.04, 0.4, 0.08, 0.25, 0.18, 1.0, 0.22** (a constant table of Omarchy's, not the own palette's), `focus-fill-alpha` and `focus-border-alpha` the hover ones as read. Without any key in `[controls]` or `[style]`, or without the file, Omarchy's defaults throughout: today's `default_controls(fg, p)` stays for the own themes only. The new lines are the design's; `missing()`'s "the default theme's value is used" stays for `colors.toml`. The doc comments on `controls()`, `Section::alpha` and the module say D73, not decisions log D32.
- **Tests (unit):** **K1** `pressed-color` missing → `--ctl-pressed-fill` the hover colour × `pressed-fill-alpha`, no line (`hover-cursor-color` other than `normal-color` in the fixture; D70's test (1), flipped). **K2** `pressed-color = "#12"` → the hover colour, with ``… isn't accepted; `hover-cursor-color` is used``. **K3** `pressed-color` and `hover-cursor-color` missing → the theme's foreground; one line, the hover's. **K4** `focus-color` missing → the hover colour, with ``shell.toml: `focus-color` is missing; `hover-cursor-color` is used``. **K5** `focus-color` = `"hover"`, `"Hover-Cursor"`, `" inherit "` → the hover colour, no line. **K6** each border missing → its state's colour, each state's colour made distinct in the fixture, with ``shell.toml: `normal-border` is missing; `normal-color` is used`` and the like. **K7** a border refused → its state's colour, with its "isn't accepted" line. **K8** each alpha missing → 0.04, 0.4, 0.08, 0.25, 0.18, 1.0, 0.22, with ``shell.toml: `normal-fill-alpha` is missing; Omarchy's 0.04 is used`` and the like; the same with `mode = "light"` (no palette in it). **K9** `focus-fill-alpha` and `focus-border-alpha` missing, the hover ones 0.3 and 0.6 → 0.3 and 0.6, the lines naming `` `hover-cursor-fill-alpha` `` and `` `hover-cursor-border-alpha` ``; the hover ones missing too → 0.08 and 0.25. **K10** an alpha refused (`1.5`, `"0.5"`) → Omarchy's default, with its line (since 2026-12-15 `1.5` is clamped to 1 and `"0.5"` read as 0.5, so K10's refused values become `"abc"` and `Infinity`: D77's B6). **K11** `normal-color`, `hover-cursor-color`, `selected-color` missing → the foreground, ``… is missing; the theme's foreground is used``. **K12** no `[controls]` and no `[style]` → the foreground at 0.04, 0.4, 0.08, 0.25 (and focus at those), 0.18, 0.22, the selected border at 1.0 and the toggle's at alpha 0, 1 px widths; exactly one line, ``shell.toml: no [controls]; Omarchy's own defaults are used``. **K13** no `shell.toml` → the same `[controls]` tokens, the tooltip, the list and the picker at their fallbacks, exactly one line, ``shell.toml: missing; Omarchy's own defaults are used``. **K14** `[style]` alone is read, with no "no [controls]" line; `[controls]` then `[style]` with one key → `[style]`'s; `[style]` then `[controls]` → `[controls]`'s; `[controls] k = a`, `[style] k = b`, `[controls] k = c` → `b`. **K15** the own themes' tests pass unchanged (Dusk and Snowday's `:root` as before). **K16** the fixture `SHELL`, the faint shells and `FALLBACK_SHELL` give no problem line and the same tokens as before.
- **Acceptance:** the tests above; S-10, S-11 and S-15 unchanged (D74).

#### D74: S-15 (Sub-phase 9's assessment)

- **No code.** The design's screenshot table and S-15's row above name its three pictures, `omarchy-fallbacks-display`, `-configuration` and `-gpu-list`, as built on 2026-12-02. Its checks and its third theme stand (the paragraph after the themes above).
- **Acceptance:** the one run at the end shows S-15's three pictures saved and its five checks passing with the new reader.

#### D75: a refusal's words (UIX-26)

- **`crates/odc-app/src/model.rs`:** `View::NotAvailable` carries its words, chosen in `view()` from `startup.may_flip`: false → today's `NOT_AVAILABLE_HEADING` and `NOT_AVAILABLE_TEXT`; true (logind reports the session active and local, can't tell, or hasn't answered; `Boot`'s default) → two new constants, **"OpenDeepCool isn't allowed in this session"** and **"The service refused this session. The journal says why."**.
- **`crates/odc-app/src/ui/mod.rs`:** `refusal_text` takes the same view (as an argument, or in `Reason::NotAuthorized`): false → "This session may not change settings." (as today); true → **"The service refused it. The journal says why."**; `Reason::Message` unchanged. `Window::refusal` passes `inputs.boot.may_flip`; `client.rs`'s `reason` is unchanged (one error name, its text never read).
- **`crates/odc-app/src/ui/window.rs`:** the not-available box's two labels take the view's words at each render (not only when built), the group's description is `"{heading}. {text}"` of the words shown, and the announcement follows D60's rule: said once when the state is entered, and once more when its words change while it shows (an `announce_once` cell in place of the `announced` flag), nothing when they stay.
- **Tests:** **(unit, `model`)** `view(&Service::Refused, …)` with `may_flip` false → the remote words; true and `Boot::default()` → the local words. **(unit, `ui/mod.rs`)** `refusal_text(Change, NotAuthorized, false)` = "Not changed. This session may not change settings."; `(Refresh, …, false)` = "Not refreshed. This session may not change settings."; `(Change, …, true)` = "Not changed. The service refused it. The journal says why." (58 characters); `(Refresh, …, true)` = "Not refreshed. The service refused it. The journal says why." (60, D62's room); `Message` as today. **(weston)** S-5 taken with `may_flip` false; S-16 (`not-available-local-dusk`) with true; with the announcement recorder: entering with true says the local words once, a change to false while showing says the remote words once, a render with no change says nothing, and the description follows. **(AT-SPI, `crates/odc-ui-e2e/src/scenarios/`)** `not_available` sets the session remote before the app reads it (`run.systemd.units.session = (true, true)`, active and remote, as `boot_remote` does) and keeps today's description; a new `not_available_local`, in the default session, expects "OpenDeepCool isn't allowed in this session. The service refused this session. The journal says why."; `refused` expects "Not changed. The service refused it. The journal says why." and "Not refreshed. The service refused it. The journal says why.".
- **Existing tests that name today's words** (read 2026-12-07), each changed to the words of its session: `src/model/tests/mod.rs` (`texts`, the view's words), `src/ui/mod.rs` (`refusals_read_as_the_design_writes_them`), `tests/window.rs` (the not-available description, lines 334ff., the remote words with `may_flip` false; the refused change's label and announcement, lines 718 and 759, the local words), `tests/announce.rs` (line 50) and `tests/announce_atspi.rs` (line 118), the local words; and the AT-SPI `states.rs` and `settings.rs` above. A test about a remote session sets `may_flip` false; one that runs with `Boot`'s default expects the local words.
- **Mockups:** no change. `not-available.html` shows the remote words, whose state is unchanged; the local words change no layout, and S-16 pins them.

After the last change, one run (owner, 2026-11-22): `cargo test -p odc-app --features weston-tests` and `cargo run -p odc-e2e -- --only app --require weston`.

### Sub-phase 9 (2026-12-15): D76 to D80, after the owner's answer of 2026-12-15 (plan D15)

The design's rows D76 to D80 and its section "Answers decided on 2026-12-15, Omarchy's alphas and the user's own `shell.toml`" hold the exact rules, the values, every problem line, the acceptance checks (A1 to A9, B1 to B7, U1 to U11, R1 to R5, W1 to W8 and the flags'), the documents to update and the sources; the labels below are the design's. Everything below is under an Omarchy theme only: **OpenDeepCool's own themes, `colors.toml`'s colours and every stock theme draw as before.** Every value in a test is made up (rule 10). **Order:** the designer's text of 2026-12-15 first, in its own `docs:` commit (the design, the spec's two Theme lines, this report's sections); then **D76 with D77** in one commit (both change how `theme()` takes an alpha, and their tests share fixtures); **D79** in a second (the bounded reads, for the two files read today); **D78** in a third (the user's file, its flag and its watch, built on D79's reading); AGENTS.md's, the README's and the project overview's lines with D78's commit or in a `docs:` commit right after it. Each commit with its tests.

#### D76: a colour's own alpha, kind by kind (UIX-25; Q-UIX-6 (a))

- **`crates/odc-app/src/theme.rs`:** a method on `Rgba` that sets the alpha (for example `Rgba::at(alpha)`, beside `times`), used wherever the design's D76 table says "replaced": `controls()`' five fills (`normal`, `hover`, `focus`, `selected` and `pressed`, today `.times(…_fill_alpha)`), `flyout()`'s `bg` (today `bg.times(bg_alpha)`, for `[tooltip]` and `[popups]`) and `picker()`'s two frames (today `selected.times(selected_alpha)` and `unselected.times(unselected_alpha)`). Every border keeps `times`: the four `[controls]` borders, the state colour that stands in for a missing one, the selected border and the chosen toggle's (`toggle_border`), and `flyout()`'s `border`. `transparent` needs no case of its own: black at 0 becomes black at the key's alpha, as Omarchy's `Util.alpha` makes it. `Shell::colour`'s doc comment ("The colour keeps its own alpha; the reading key's own alpha, never a followed key's, multiplies it") says instead that the reading key's kind decides: replaced in a fill, a background and a frame, multiplied in a border; the module's doc names D76.
- **Tests:** A1 to A9; the three checks that change (`a_given_pressed_colour_fills_a_pressed_control`, `a_reference_is_followed_to_its_colour`, and `every_form_omarchy_s_shell_takes_is_read`, whose `in_both` reads each form through `[controls] normal-border` at `normal-border-alpha = 1.0` and `[popups] border` at `border-alpha = 1.0`, plus a check that each form fills at the fill alpha alone).
- **Acceptance:** those tests; the whole-theme checks (`ROOT`, `sample`, the faint shells, `FALLBACK_SHELL`) unchanged, since no fixture fill, background or frame carries an alpha of its own (their only such colours are `focus-border` and the `[hyprland]` gradients, read by borders); the weston pictures unchanged (D80).

#### D77: an alpha, as Omarchy's readers take it (UIX-25; Q-UIX-6 (b))

- **`theme.rs`:** one alpha reader for the fifteen keys of the design's list (`Reader::alpha`, `Section::alpha` and `alpha_or`, and the focus alphas' fallback to the hover ones go through it), in the design's six steps:
  - a bare `Value::Number` is its number;
  - a `Value::Quoted` is read by JavaScript's `Number` grammar: trimmed of `js_space` (the same set as `StrWhiteSpaceChar`); empty is 0; `0x`/`0X`, `0o`/`0O` or `0b`/`0B` followed only by one or more digits of that base is that integer; else the decimal shape `[+-]?([0-9]+(\.[0-9]*)?|\.[0-9]+)([eE][+-]?[0-9]+)?` is checked before `f64::from_str`, which would also take `inf`, `infinity` and `nan`; anything else is no number;
  - no number, or a number that isn't finite: refused, with the key's fallback and today's "isn't accepted" line; `Value::Word` and `Value::List` refused as today;
  - above 1 or below 0: clamped to 1 or 0, with a new `shell_problem` form, ``shell.toml: `‹key›` = ‹shown› is outside 0 to 1; 1 is used`` (or `0 is used`); −0 written as 0;
  - a whitespace-only quoted alpha must reach this reader as itself (0), while `Shell::get`'s "white space alone is missing" stays for colour and width keys; `Value::number()` stays for the widths and their side keys (D13 and D70 unchanged).
- **Tests:** B1 to B7; B6 flips D71's S9 and D73's K10 (above); B7 widens `known_form`.
- **Acceptance:** those tests; the property test (S11) with the new line form; P10-05's injected-text checks (`assert_only_written_values`) passing for the alpha forms too.

#### D79: the three files read by one rule (UIX-27)

- **`crates/odc-app/src/ui/omarchy.rs`:** one reading function for a path, returning missing, refused with its cause, or the text (for example an enum with those three cases), used for `colors.toml` and `shell.toml` in `load` and, from D78, for the user's file:
  - open read-only and without blocking (`O_NONBLOCK`; for example std's `OpenOptionsExt::custom_flags` with the flag's value from `rustix`, already a dependency, whose `fs` feature would then be needed; check the API first, AGENTS.md, Context7); `NotFound`, a dangling link included, is missing;
  - check the opened file (`File::metadata`, which reads the opened descriptor, never the path again): not `is_file()` → refused, `not a plain file`; longer than 1,048,576 bytes → refused, `more than 1048576 bytes`;
  - read at most 1,048,577 bytes (`Read::take`); more than 1,048,576 → the same refusal; not UTF-8 → `not UTF-8`; any other error → refused with the error's own text on one line.
- **The lines** are the design's D79 table, logged with `theme: ` as today: a refused `colors.toml` takes the not-TOML line's place and gives no Omarchy theme; a refused theme's `shell.toml` gives ``shell.toml: can't be read (‹why›); Omarchy's own defaults are used`` in place of the "missing" line, so `theme()` needs to tell the two apart (a file outcome, or the line handed in).
- **Tests:** R4 for `colors.toml` and the theme's `shell.toml` (a FIFO and a folder in each place, 1,048,576 and 1,048,577 bytes, a byte `0xff`, mode 000 skipped as root), and a theme's `shell.toml` that is a link.
- **Acceptance:** those tests; `no_folder` and `switch` unchanged.

#### D78: the user's own `shell.toml` (UIX-24; Q-UIX-6 (c))

- **`crates/odc-app/src/flags.rs`:** `omarchy_config: Option<PathBuf>` for `--omarchy-config DIR`, with the other flags' rules (both forms, once, never empty, never with `--report`); `NAMES` six; `USAGE`; `testing()` counts it; the module doc's "the five the tests give" becomes six.
- **`crates/odc-app/src/main.rs`:** `config_dir`, a pure function of the flags and `HOME`'s value: the flag's folder when given; none when another test flag is given without it; else `HOME` joined with `.config/omarchy`; none without `HOME`. It goes to `LiveTheme::first` and `LiveTheme::follow` beside the state folder.
- **`theme.rs`:** `theme()` takes the user's file too (a third argument, or D79's outcome): each file parsed by `Shell::parse`, then merged as the design's D78 point 4 (the user's value replacing the theme's in place, a new key appended in the user's order), each entry keeping its origin; `[controls]` and `[style]`, the references (both ways, the same 16) and the fallbacks over the merged entries; `Reader`'s quiet set from the theme's file alone (missing or refused: quiet, whatever the user's gives); `shell_problem` labelled by the origin of the value it names (``shell.toml:`` or ``~/.config/omarchy/shell.toml:``), "is missing" and "no [section]" lines always ``shell.toml:``; a refused user's file gives its D79 line and merges nothing.
- **`ui/omarchy.rs`:** `load` reads the user's file only when it is given one, after `colors.toml` was found and is TOML; `LiveTheme` keeps the user's folder and whether the system's theme is followed (true at the start, the defaults); `watched` adds, while it is followed, the user's folder or its nearest existing parent, and, when the user's `shell.toml` is a link, the folder of the file it names, found again at each `watch`; one method for the window, telling it the followed state: turned on, it reads at once, the user's file included, and gives the fresh tokens back for the window to apply in the same turn, so no frame shows the theme without the user's keys; turned off, it drops the user's folder's monitors, and later loads leave the file alone.
- **`ui/window/follow.rs`** (and `main.rs`, which sets it after `LiveTheme::follow`): a hook the window calls when `UseSystemTheme` changes, which returns the tokens without calling back into the window: a call of `window.omarchy_theme` from inside `apply_theme` would re-enter it and let the older tokens win.
- **Tests:** U1 to U11 (unit); R1 to R5 (the reader); the flags' and `config_dir`'s (unit); W1 to W8 (weston, `tests/theme.rs`, made-up state and user's folders handed to `LiveTheme` as `main.rs` hands them).
- **Documents:** AGENTS.md's "Omarchy 4 theming" line; the README's paragraph on the app and its flags; the "Phase 12 update" of `docs/prp/solution-reviews/project-overview.review.md`, its settings app lines (six test flags; the theme reader, D76 to D79, in place of "alphas outside 0 to 1 … are refused"); the code's module docs (`theme.rs`, `ui/omarchy.rs`, `flags.rs`). The PRD's Technical Approach, Theme, is the orchestrator's (section 10).

#### D80: no code

- The stock themes, the pictures (S-1 to S-16) and the mockups don't change; `tools/mockups` and `mockups-src` are untouched.
- **D65's local check** (kept outside the repository, copied in for the run and deleted after it, never committed: rules 12 and 14) runs once over the 24 stock themes of the installed Omarchy, all of which now have a `colors.toml`: 0 problem lines, and anduril-bluechip's figures computed by the code, which replace Appendix B's hand figures where they differ (section 9). No stock theme has a user's file, and the check gives none.
- No stock theme takes the "no `colors.toml`" path any more (osaka-jade took it). The weston test `no_folder` (`crates/odc-app/tests/theme.rs`) covers a state with no theme folder at all, which reaches the same branch of `load`; R2 adds the case osaka-jade was, a theme folder that holds other files and no `colors.toml`, with the user's file beside it never opened.

After the last change, one run (owner, 2026-11-22): `cargo test -p odc-app --features weston-tests` and `cargo run -p odc-e2e -- --only app --require weston`; the commit guard runs the build, the tests, clippy, rustfmt and the documentation on each commit.

## 8. Changes actually implemented

Built on 2026-12-01 and 2026-12-02, as section 7 specifies, except where this section or section 9 says otherwise. Each design change went in with or before its code, and section 11 gives every commit.

1. **D57** (`e038b47`; design `3ba2945`): the scale rules in `app.css` (GTK's ring on the trough off, the highlight's border in the accent with `--radius-bar`, the marks in `--muted`); the window check `scale_tokens`, in Dusk, Snowday and both made-up Omarchy-like themes.
2. **D58, revised** (`e37e98a`; design `4ab3eda`): in `theme.rs`, `Surface`, `Tokens.tooltip` and `Tokens.popups`, `[tooltip]`, `[popups]` and `[hyprland]` read with the template's fallbacks and their problem lines, and the seven tokens; in `app.css`, section 7's rules and one more it didn't list, `popover listview { background-color: var(--none); color: var(--pop-fg); }`, because GTK's own theme gives a list view a background and a text colour of its own, which covered the card (section 9); the unit and stylesheet checks, and the window check `gpu_list` with S-8's three pictures and the classic scrollbar.
3. **D59** (`7039ef3`; design `c95832e`): the linked toggles' inner corners in `app.css`; the window check `linked_corners`.
4. **D60** (`a893ace`; design `1383664`): "Refreshed", a banner's text when it shows or changes, and the lost reading's line when it shows or changes, announced from `window.rs`; the window check `status_messages`.
5. **D61** (`42d9d43`; design `185291f`): the Rotation and Temperature unit groups named, and the dimmed Use system theme switch described, in `config_page.rs`; the window names check, and the AT-SPI scenarios `names` and `first_start` in `odc-ui-e2e`.
6. **D62** (`14788c6`; design `ff47cf3`): the notice at 60 characters (`window.rs`), the group reasons at 30 (`display_page.rs`), the GPU button's label at 30 with the middle ellipsis (`dropdowns.rs`); the window checks `long_feedback`, `long_reason` and `two_alike_gpus`, with S-12's and S-13's pictures.
7. **D63** (`7fa2584`): the dead `dropdown.warn` rule removed. The designer's textual corrections (Appendix C) went in one `docs:` commit, `8c4e542`.
8. **D64, revised** (`8d73282`; design `fe9e5e9`): the checks and pictures S-1 to S-14 (S-8 came with D58, S-12 and S-13 with D62, S-14 with D66, D67's checks with D67), and `configuration-startup` taken at the page's end. S-7 takes the design's second branch: the headless session doesn't draw the header bar (section 9), so its check records that and checks the gear's state.
9. **D65** (`4b3b28c`; the owner's rule in the design and the spec, `9921659`): the three comments, word for word; no colour or alpha changed; the local check over the 23 stock themes, run and never committed (section 9).
10. **D66** (`3c72d72`; design and spec `0bdb617`): `window_style::inactive_alpha`, the four backdrop tokens and the `:backdrop` rules, a missing `selection` at 0.35; the unit checks and the window check `backdrop` (S-14).
11. **D67** (`526e532`; design `62a5db4`; the fill check tightened in `f54617e`): `[image-picker]` and `selected-border-width` read in `theme.rs`, and the three tokens; the window class `omarchy` in `follow.rs`; the `window.omarchy` rules in `app.css`; the unit, theme and window checks (`omarchy_chosen`). **Revised** on 2026-12-02 (`49f044c`; design `5e659c9`): the token `--pick-ring`, 3 px less the widest side of the normal width and at least 0, and the chosen tile's rule `box-shadow: inset 0 0 0 var(--pick-ring) var(--pick-selected)`, so the frame is 3 px; a missing picker key takes Omarchy's own default (the foreground at 0.28, the accent at 1.0), where `[controls]`' normal border stood in; unit tests (3), (5) and (7) as revised; S-11's check (2) on three rows of the picker's colour and the fill under them; S-15's Display part, (1) and (2), with the third made-up theme.
12. **D68** (`b688ad8`; design `f0b9ae5`): `row()`'s vertical size group for the six titles, which no longer wrap, in `config_page.rs`; the window check `titles_on_text`; the design's two hand figures replaced by measured ones in the same commit (section 9).
13. **D69** (`12dfc03`; design `2a644ac`), built on 2026-12-02 after the first build's pictures found UIX-22: the ring rule in `app.css` takes `:focus:focus-visible`, with section 7's comment; the shared window check `ring_alone` (`tests/common/mod.rs`), run in S-9 on a tile, a Rotation toggle that isn't the group's first, the Peak dots switch and the Bar fall scale (Dusk and Snowday), and in S-11 on the chosen tile and the chosen Rotation toggle (both made-up Omarchy-like themes). It draws the window with focus hidden and shown, saves the second drawing, and checks (1) and (2) as section 7 gives them.
14. **D70** (`da7e14b`; design `5e659c9`): in `theme.rs`, a given `[controls]` `pressed-color` fills a pressed control at `pressed-fill-alpha` (without one, `normal-color`, decisions log D32, no problem line); `hover-cursor-border-width` and `focus-border-width` read, 0 on every side writing that state's border at alpha 0, a missing one taking the width before it in Omarchy's chain with its line; a list's or a tooltip's missing `border` the accent or the foreground; the tooltip's `border-width` into the new token `--tip-border-width` (else the normal width, at least 1 px), and a list without one the normal width; `:root` has 47 tokens. In `app.css`, the tooltip's rule as section 7 gives it. Unit tests (1) to (7); S-15's Configuration part, (3) to (5); the weston theme test's sample `shell.toml` gains the two widths Omarchy's template writes.

Items 11's revision and 14 came from Phase 12's Sub-phase 8, the code review (`docs/prp/deep-review/code-review.md`, CRV-05 and CRV-04), which sent its UI findings back to the designer and the implementer (plan D10).

**Not built:** D56, withdrawn on 2026-12-01 (D65); Q-UIX-1's change (answered no); nothing for Q-UIX-5 or Q-CRV-1, which wait for the owner, so decisions log D32's fallbacks and P10-05's colour forms stand.

**Sub-phase 9 (2026-12-07):** D71 to D75, built on 2026-12-07 as section 7's last part specifies and in its order, the designer's text first. Section 9 gives the tests and the points where the code had to read section 7 one way of two; section 11 gives the commits.

15. **The designer's files** (`ea0db58`): `docs/design/settings-app.md` (D71 to D75, the answers section, and the passages on the forms, the fallbacks and the refusal) and this report (the revision note, sections 1, 4, 5 with UIX-25 and UIX-26, 7, 10 and 12), committed as the designer wrote them. No mockup, mockup source or line of `docs/spec/` changes, and none had to: the mockups check passed in each workspace run.
16. **D71 and D72** (`b90b019`), in `crates/odc-app/src/theme.rs`:
    - the line reader `Shell::parse` replaces `shell_table`'s TOML parse, with the design's grammar (`section_line`, `key_line`, `number_len`): each line trimmed of JavaScript's `\s` (`js_space`, a byte-order mark included); sections, quoted values, numbers, lists of two to four numbers and words, each value keeping its kind (`Value`); a repeated `section.key` taking its later value in the place of its first line;
    - one colour reader for every `shell.toml` colour key, `Shell::colour`: a gradient's first part that isn't an angle (`first_part`), a reference, the roles (`OwnColours::role`), then the literals (`literal`, `decimal_colour`); `parse_colour` stays for `colors.toml`;
    - references followed through the whole file, lowercased (`Shell::reference`); a chain ends at a loop, a missing key, a value that is no colour, or a 17th reference (`MAX_REFERENCES`), each with the key's fallback and its line (`Refusal`, `shell_problem`). `Section::resolve`'s `hyprland.` hop and the `hyprland` table are gone;
    - alphas and widths as before (P10-05): an alpha is a bare number from 0 to 1, a width 0 to 16 px; the module's doc lists the forms and names D71 to D73;
    - `proptest-regressions/theme/tests.txt` keeps the case the property test found in the old reader (section 9).
17. **D73** (`1786c3f`), in `theme.rs`:
    - `controls()` reads `[controls]` and `[style]` as one, through `Shell::control`: where both give a key, the one whose `section.key` first appears later in the file wins;
    - a missing or refused key takes the design's D73 table, through `Reader` (`colour`, `optional_colour`, `focus_colour`, `alpha`, `omarchy_alpha`): the state colours are the theme's foreground; `pressed-color` and `focus-color` (and `focus-color`'s words `hover`, `hover-cursor` and `inherit`) the hover colour; each border its state's colour; the alphas Omarchy's 0.04, 0.4, 0.08, 0.25, 0.18, 1.0 and 0.22, the focus alphas the hover ones as read;
    - without `[controls]` and `[style]`, or without the file, Omarchy's defaults, under one line each;
    - `default_controls` stays for the own themes only; the doc comments on the module, `controls()` and `Section::alpha` name D73.
18. **D74:** no code. The final run saved S-15's three pictures and passed its five checks with the new reader (section 9).
19. **D75** (`3b59f56`):
    - `model.rs`: `View::NotAvailable { heading, text }`, its words chosen in `view()` from `Boot::may_flip`, with the new constants `NOT_ALLOWED_HEADING` and `NOT_ALLOWED_TEXT`;
    - `ui/mod.rs`: `refusal_text(what, why, may_flip)`, which `Window::refusal` calls with the window's own `Boot`; `client.rs` is unchanged;
    - `ui/window.rs`: the two labels are built empty, and `show_not_available` sets their words and the group's description at each render where they change, announcing them through `announce_once` with a new cell, `not_available_said`, in place of the `announced` flag. Any other view clears the cell, saying nothing;
    - `crates/odc-ui-e2e/src/scenarios/`: `not_available` in a remote session, the new `not_available_local` (31 scenarios), and `refused` with the local words.

**Built now, not built on 2026-12-02:** Q-UIX-5's and Q-CRV-1's answers, D73 and D71 with D72; the "Not built" line above is that build's. **Not built (Sub-phase 9):** Q-UIX-6, open, as the brief asks. A colour's own alpha is still multiplied by the key's alpha everywhere (decisions log D39); an alpha outside 0 to 1, or in quotes, is still refused (P10-05); the user's own `~/.config/omarchy/shell.toml` is still not read.

**Sub-phase 9 (2026-12-15):** D76 to D79, built on 2026-12-16 as section 7's 2026-12-15 list specifies and in the designer's order: the designer's text first, then D76 with D77, D79, and D78 with the documents it makes true. D80 changes no code. Section 9 gives the tests, the checks and the points where the code had to read section 7 one way of two; section 11 gives the commits. The "Not built (Sub-phase 9)" sentence above is the 2026-12-07 build's: Q-UIX-6's answer is built now.

20. **The designer's files** (`84899f3`): `docs/design/settings-app.md` (rows D76 to D80, the section "Answers decided on 2026-12-15, Omarchy's alphas and the user's own `shell.toml`", and the dated notes where D39's multiplication, P10-05's alpha rule, Q-UIX-6 or the stock themes' counts were stated), the spec's two Theme lines (`docs/spec/settings.md`: "The files it reads then" under Use the system's theme, and the last sentence of Opacity and blur), and this report (the revision note; sections 1 to 7, 10 and 12; the dated notes and the notes for the implementer in sections 8, 9 and 11; Appendices A2 and B), committed as the designer wrote them. No mockup, mockup source or state changed, and the mockups check passed in each workspace run.
21. **D76 and D77** (`2cb8d28`), in `crates/odc-app/src/theme.rs`:
    - `Rgba::at`, beside `times`, gives a colour its key's alpha in place of its own: `controls()`' five fills, `flyout()`'s background for `[tooltip]` and `[popups]`, and `picker()`'s two frames. Every border keeps `times`, the colour's own alpha times the key's: the four `[controls]` borders, the state colour that stands in for a missing one, the selected border and the chosen toggle's, and `flyout()`'s border. The key that reads the colour decides, never a key a reference names; text and `colors.toml`'s colours drop their own alpha as before. `Shell::colour`'s comment and the module's doc say so and name D76;
    - one alpha reader, `Alpha::of`, for the fifteen keys (`Reader::alpha` and `omarchy_alpha`, `Section::alpha` and `alpha_or`, and the focus alphas' fallback to the hover ones go through it): a bare number as it is; a quoted text as JavaScript's `Number` reads it (`js_number`: trimmed of `js_space`, nothing left being 0; `0x`, `0o` and `0b` integers through `js_integer`, exact, and finite below JavaScript's bound; the decimal shape checked before `f64::from_str`, so `inf` and `nan` never reach it); a word, a list, or no finite number refused with the key's fallback and its "isn't accepted" line; a number outside 0 to 1 clamped, with the new line ``shell.toml: `‹key›` = ‹shown› is outside 0 to 1; 1 is used`` (or `0 is used`), and −0 written `0`. A quoted value of white space alone reaches the alpha reader as itself (0), while a colour or a width still reads it as missing; `Value::number()` stays for the widths.
22. **D79** (`8616992`):
    - `crates/odc-app/Cargo.toml`: rustix's `fs` feature beside `time`, and no new crate. `Cargo.lock` didn't change, since `odc-audio` already builds rustix with `fs`; `cargo deny --locked check` passed;
    - `ui/omarchy.rs`: `read`, one rule for the three files: `rustix::fs::open` with `OFlags::RDONLY | NONBLOCK | CLOEXEC`, the descriptor taken as a `File` and checked through its `metadata()`, never the path again. It is refused unread when it isn't a plain file (`not a plain file`) or holds more than 1,048,576 bytes (`more than 1048576 bytes`); at most 1,048,577 bytes are read (`take`), more giving the same refusal; then `not UTF-8`, and any other error in the system's words, on one line. Only `NotFound`, a link that names nothing included, is missing. `load` reads `colors.toml` and `shell.toml` through it, and a refused `colors.toml` is logged ``theme: colors.toml: can't be read (‹why›); there is no Omarchy theme``, in the not-TOML line's place;
    - `theme.rs`: `Contents` (`Missing`, `Refused`, `Text`) and `theme_of(colors, shell, user)`, which `theme()` wraps. A refused `shell.toml` gives ``shell.toml: can't be read (‹why›); Omarchy's own defaults are used`` in place of the "missing" line.
23. **D78** (`d84b063`):
    - `flags.rs`: `--omarchy-config DIR`, the sixth test flag, with the other flags' rules (both forms, once, never empty, never with `--report`), in `NAMES`, `USAGE` and `testing()`; the module's doc says "the six the tests give";
    - `main.rs`: `config_dir(flags, home)`: the flag's folder; none when another test flag is given without it; else `HOME`'s `.config/omarchy`; none without `HOME`. It goes to `LiveTheme::first` and `LiveTheme::follow` beside the state folder;
    - `theme.rs`: each `Shell` entry keeps its file (`File::Theme` or `File::User`); `Shell::under` merges the user's entries over the theme's as `mergeShell` does, a user's value in its key's place and the user's own keys after, in its order. `[controls]` and `[style]`, the references (both ways, the same 16) and the fallbacks read the merged entries. Missing keys and sections are named only when the theme's file was read; a missing or refused one is its one line, whatever the user's gives. A value's line carries its file's label (`shell.toml:` or `~/.config/omarchy/shell.toml:`), a missing key's or section's always `shell.toml:`; a refused user's file gives ``~/.config/omarchy/shell.toml: can't be read (‹why›); it isn't used`` and merges nothing;
    - `ui/omarchy.rs`: `load(state, config, log)` reads the user's file only when given its folder, after `colors.toml` was found and is TOML. `LiveTheme` keeps the user's folder and whether the system's theme is followed (true at the start). While it is, `watched` adds the user's folder, or its nearest existing parent, and the folder of each file a linked user's `shell.toml` names (`link_folders`, at most 40 links, as many as the kernel follows in one path), found again at each `watch`. `set_followed`, turned off, drops the user's folder's monitors; turned on, it reads at once and gives the fresh tokens back;
    - `ui/window.rs`, `ui/window/follow.rs` and `ui/window/probes.rs`: the hook `Window::on_follow_system`, which `LiveTheme::follow` installs, holding the theme weakly. `Window::state()` calls it through `system_followed` when `UseSystemTheme` changes, before `apply_theme`, so the first theme the window applies after the switch has the user's keys; `shown_tokens()` lets the weston checks read the tokens the window holds;
    - the module docs of `theme.rs`, `ui/omarchy.rs` and `flags.rs`;
    - the documents it makes true, in the same commit: AGENTS.md's "Omarchy 4 theming" line; the README's paragraph on the app and its flags (six test flags, `--omarchy-config`, the user's own `shell.toml` merged and followed); the "Phase 12 update" of `docs/prp/solution-reviews/project-overview.review.md`, its settings app lines (the tests' six flags; the three files with D79's bounded reads, the user's file read only while the system's theme is followed, D76's and D77's alphas, in place of "alphas outside 0 to 1 … are refused"), the table above it kept; and the PRD's Technical Approach, Theme, which gains the user's file, dated and citing plan D15 (the brief gave it to this round; section 10 had left it to the orchestrator).
24. **D80:** no code. The pictures are unchanged, no mockup or mockup source changed, and D65's local check ran once over the 24 stock themes (section 9).

**The designer's files, committed:** `docs/design/settings-app.md` (as the designer wrote it, but for D68's two measured figures of the first build), `docs/design/mockups-src/app.css` and `app.js` (as written), the two Theme lines of `docs/spec/settings.md` (lines 103 and 109, as written), the mockups regenerated with each design commit (no state in `tools/mockups/src/lib.rs` changed), and this report, whose figures section 9 corrects where the code differs. The designer's second revision of 2026-12-02: its corrections of what was already built (D58's list-view rule, D67's border over the fill, D68's intended growth) in one `docs:` commit, `acd6630`; D69's design text in `2a644ac`; its report text (the revision note, sections 1, 3 to 7, 10 and 12, Appendices A and C, UIX-22) with this report's commit `a7688b6`. D69 changes neither the mockups nor the spec. The designer's third revision of 2026-12-02, for the code review's findings: the design text of D67's revision and of D70, with the mockups' sample Omarchy theme and the 24 regenerated mockups, in one `docs:` commit, `5e659c9`, since the text interleaves the two decisions (one answers section with Q-UIX-5, one S-15 row, the token table and its count) and the mockups check ties the sheet to the mockups; each decision's code in a commit of its own; its report text (the revision note, sections 1, 3, 4, 5 with UIX-23 and UIX-24, 7, 10 and 12, Appendix C) with this report's last commit.

## 9. Tests and validation results

**At each commit:** the commit guard passed every commit of section 11; for those that touch code, the design or the mockups it ran the build, clippy with `--all-features` and `-D warnings`, `cargo fmt --check`, `cargo test --workspace` and the udev rules check (the report's commits touch none of these, so it ran its other checks only). `cargo test --workspace` also ran by hand before each commit of 2026-12-02, `8d73282`, `f54617e`, `acd6630`, `2a644ac` and `12dfc03`: each time 779 passed, 0 failed, 6 ignored, in 118 suites. After the code review's commits it ran before `5e659c9` (785 passed), `49f044c` (786) and `da7e14b` (791), each with 0 failed and 6 ignored, in 119 suites.

**After the last change** (`da7e14b`, D70's fix, 2026-12-02):

- `cargo test -p odc-app --features weston-tests`: 222 passed, 0 failed, 1 ignored, in 24 suites. The window checks: `window.rs` 20, `config_page.rs` 19, `window_style.rs` 12, `live_tiles.rs` 10, `display_page.rs` 9, `size.rs` 7, `theme_choice.rs` 7, `theme.rs` 3 and `weston.rs` 3 (1 ignored), with the crate's 107 unit tests and the three suites the code review added. S-15 adds one check to `window_style.rs` (its Display part) and one to `config_page.rs` (its Configuration part). After D69's fix (`12dfc03`) the run gave 209 passed, 0 failed, 1 ignored, in 21 suites, as the first build's had.
- `cargo run -p odc-e2e -- --only app --require weston`: 30 of the 31 scenarios passed against the fake service and the fake systemd, weston real. `app_real` failed as expected (exit 1): the installed package's service runs without `--dev`, so the dev interface it needs isn't there. It needs `--dev-interface` and the owner's password: deferred to Sub-phase 10 (plan D1). The earlier runs gave the same.
- `cargo run -p odc-mockups -- docs/design/mockups` wrote the 24 mockups and changed no file (they were regenerated in `5e659c9`); `cargo test -p odc-mockups`: 5 passed, 0 failed.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items`: both built, no warning (`cargo doc -p odc-app` the same before the code review).

**Each check failed first.** Each window check of a fix was run against the code before the fix, the old stylesheet or code put back for the run and restored after it: D57 showed GTK's blue in the bar's edge rows, then GTK's second ring 10 px out; D58 GTK's own list-row colours, then GTK's grey slider; D59 the card at an inner corner; D60 no announcement; D61 different names; D62 a 653 px GPU box, a 626 px Temperature column against 283, a 778 px notice; D66 an inactive alpha of 0.988, not 0.96; D67 no class `omarchy`; D68 a 15 px title beside a 34 px control. S-10 failed with the preview's theme change disabled (Snowday's lit dot kept Dusk's colour) and passed once it was restored. D69, with the old `:focus-visible` rule put back: S-9's and S-11's checks failed on their first control, a tile, naming its flow box, the boxes of its group, the page's content, its viewport and its scrolled area. Run once more with the last assertion printing instead of failing, they showed the same on every box around each of the six controls: for the toggles the linked group, the row, the card, the page's content, its viewport and its scrolled area; for the switch and the scale the row, the card, the page's content, its viewport and its scrolled area. All 180 changed points took exactly the theme's accent (Dusk's, Snowday's and the two made-up themes'), so the app's ring was the only change. With `:focus:focus-visible` both checks pass.

The code review's two, each test written first and run on the code before its change, which went in a step at a time:

- **D67's revision:** before it, four unit tests failed (the root block without `--pick-ring`, the picker's fallbacks, the ring's widths, the stylesheet's ring); S-11's check (2) failed on the frame's third row, which was the tile's fill (a 2 px frame); S-15's (1) failed on an unchosen tile's border, the controls' border at 0.4 where the foreground at 0.28 belongs. With the picker's fallbacks in, S-15 passed and S-11's (2) still failed; with `--pick-ring` in, both passed. S-15's (2) can't fail before the revision: over its 2 px normal border the old fixed 1 px ring already made 3 px. Run once with a ring that doesn't shrink (2 px over the 2 px border), it failed, the pixel 3 px inside being the accent, so it pins the ring's shrinking for a wider border; S-11's (2) is the one that fails on the old 2 px frame.
- **D70:** before it, ten unit tests failed; S-15's Configuration part failed on (3), the pressed toggle in the normal colour. With the pressed colour in, it failed on (4), the hovered toggle's border; with the state widths in, on (5), the list's 1 px border in the `[hyprland]` colour; with the list's and the tooltip's fallbacks in, it passed.

**Where the code differs from the design's figures** (the code wins):

- **D68** (`b688ad8`): measured in the window tests' headless weston, the GPU row's hint starts 16 px lower (the hand figure: about 19) and the row grows 11 px, 55 to 66 px (the hand figure: up to about 8); the page went from 742 × 844 to 742 × 855 px. Both figures are replaced in the design's D68 row and Rows paragraph, and in section 7. Acceptance (5): the width held; the height grew 11 px, 1 px over the 10 px bound taken from the hand figure, which is the size group's exact growth of the one row that grows.
- **D67**, acceptance (1) and (7): a border pixel is the border's colour over the tile's or toggle's own fill, which GTK paints under the border, and that over the ground or the card; the checks expect that. (3) allowed 3 levels summed over the channels; it now holds each channel to 1, as specified (`f54617e`).
- **S-10**: its parenthetical gives a tile's border under an Omarchy theme as `foreground` at `normal-border-alpha`; since D67 the tiles take the picker's unselected border, and the check expects that, over the tile's fill, besides the fill itself ("a tile's fill or border").
- **D58**: the open list needed the `popover listview` rule of section 8. Without it GTK's own list background covered the card and the card's check failed.

The designer's second revision of 2026-12-02 takes these four into the design (`acd6630`) and into section 7.

**The code review's two, as built against section 7:**

- **GTK takes a variable as a `box-shadow` length:** `inset 0 0 0 var(--pick-ring) var(--pick-selected)` gives no CSS problem (the stylesheet check) and draws the 3 px frame S-11 and S-15 measure, so the whole shadow needs no token of its own.
- **S-15's open list** is drawn by GTK on a surface of its own, as S-8's, so it can't show in the page's picture: `omarchy-fallbacks-configuration` is the page, with the focused toggle, and the list is saved beside it as `omarchy-fallbacks-gpu-list`, a third name the design's list doesn't have.
- **The new problem lines** use the existing form. A missing `hover-cursor-border-width` or `focus-border-width` names the key that stands in (`` `normal-border-width` is used ``, `` `hover-cursor-border-width` is used ``), not "the default theme's value", which isn't what is used; a `pressed-color` that isn't a colour names `` `normal-color` ``. A list's `border-width` that isn't a width names "the normal width", and a tooltip's "the normal width, at least 1 px".
- **The weston theme test's sample `shell.toml`** lacked `hover-cursor-border-width` and `focus-border-width`, which Omarchy's template writes; D70 named them as missing, so the sample gained both, at 1.

**Contrast figures.** D65's local check computes every figure of Appendix B from the code. At the table's precision 38 hand figures differ, each by one step in its last digit; only vantablack's pair 12 (a lit against an unlit dot) is more than 0.1 off (the code's 12.18, shown as 12.3). All 38 now give the code's figure, and none crosses its need, so no ✗ changed (pair, hand figure → the code's):

- Dusk: 10 7.0 → 6.9; 12 6.4 → 6.5. Snowday: none.
- ethereal: 11 7.7 → 7.6; 13 on the card 2.95 → 2.96. everforest: 11 4.36 → 4.35. flexoki-light: 10 12.5 → 12.6; 11 10.3 → 10.2. gruvbox: 11 4.39 → 4.38.
- hackerman: 9 9.4 → 9.3; 10 10.9 → 10.8; 15 5.6 → 5.5. last-horizon: 9 4.5 → 4.4; 10 and 11 11.7 → 11.6. lumon: 12 7.7 → 7.8; 15 4.35 → 4.33. miasma: 9 2.56 → 2.57; 15 3.45 → 3.43.
- nord: 9 2.87 → 2.89; 10 5.7 → 5.8; 12 5.5 → 5.6; 13 on the card 2.5 → 2.6. retro-82: 9 6.0 → 5.9; 10 8.6 → 8.5; 15 4.47 → 4.45. ristretto: 1 11.0 → 10.9; 12 6.9 → 6.8.
- solitude: 9 3.2 → 3.1; 10 and 11 7.8 → 7.7; 15 4.25 → 4.24. starship: 13 on the card 3.35 → 3.36. tokyo-night: 5 8.6 → 8.5; 10 5.6 → 5.7; 12 5.5 → 5.4. vantablack: 12 12.3 → 12.2. white: 11 7.7 → 7.8. jade-horse: 13 on the card 2.95 → 2.96.

The same figures cited elsewhere are corrected: the chosen toggle's label in everforest and gruvbox, 4.35 and 4.38 (sections 4, 5 and 10, Appendix A); the pressed gear in miasma and nord, 2.57 and 2.89 (UIX-03, Appendix A); the own themes' dots, 6.5 to 8.9 (section 3). The window checks compare colours, not ratios, so they pin no contrast figure of their own.

**D65's local check** (2026-12-02): a test file kept outside the repository, copied into `crates/odc-app/tests/` for each run and deleted after it, never staged or committed (rules 12 and 14). It reads the installed stock themes that have a `colors.toml`, renders each one's `shell.toml` from Omarchy's template as `omarchy-theme-set-templates` does, from the colour tables `omarchy-theme-color` prints, and gives both to `theme()`. The 23 themes: catppuccin, catppuccin-latte, ethereal, everforest, flexoki-light, gruvbox, hackerman, jade-horse, kanagawa, last-horizon, lumon, lupine, matte-black, miasma, nord, retro-82, ristretto, rose-pine, solitude, starship, tokyo-night, vantablack, white (osaka-jade has no `colors.toml`; on 2026-12-15 osaka-jade is gone and anduril-bluechip is new, so the check's next run reads 24 themes, section 7's D80). The result: 0 problem lines; every token as given (the nine `colors.toml` keys, `[controls]`' eight colours at the template's alphas, `[tooltip]`'s and `[popups]`' colours and the card's border width, D67's three); the figures as above.

**Section 10's unverified points, as the tests found them:**

- **GTK 4.24's theme rules** (marks, highlight, the trough's ring, scrollbars, the list's rows): read again in GTK 4.24.1's own source (`_common.scss`), and the window checks confirm the marks, the bar, the one ring, the list's rows and the classic scrollbar's slider. They also found the list view's own background (D58 above).
- **The header bar and the GPU list's popover in the headless session:** the popover renders (`WidgetPaintable`; S-8's pictures). The header bar doesn't: the tests' weston runs the kiosk shell, which fullscreens every window, and GTK hides a fullscreen window's title bar (`update_csd_visibility` in GTK 4.24.1's `gtkwindow.c` sets it visible only when the window is decorated and not fullscreen). The check found the window fullscreen and the bar unmapped, 0 × 0, so S-7 records that and checks the gear: pressed, shown and usable with the close icon beside it, the Configuration page shown, up again after Back. A picture would need the desktop shell, which only the end-to-end run uses.
- **Tooltips' pixels**: still **unverified**. No check hovers; the unit and stylesheet checks pin the tokens, the rules and, since D70, the tooltip's width. Whether the `:root` tokens reach a tooltip's own surface is settled since by GTK's source, not by pixels (section 10, from the code review's reading).
- **An inactive window (D66):** the in-process tests' weston has no seat, and a second toplevel left both windows inactive and neither in GTK's backdrop state (measured 2026-12-02). So S-14's check sets the backdrop state on the window as GTK does when its toplevel loses focus (`ensure_state_flag_backdrop`, GTK 4.24.1). The ground's alpha is 0.96 inactive and 0.985 active again with the made-up dark Omarchy-like theme in Transparent, and 0.985 in both with the own theme (±0.004). In S-14's picture GTK's own `:backdrop` rules dim or recolour nothing: the labels, tiles, dots and the picker frame keep the theme's colours. A real focus change stays unchecked in process.
- **A `[popups]` without `border-width`:** what Omarchy's shell draws stays **unverified** (its code wasn't read); the app draws 1 px.
- **D67's frame and D68's offsets:** the 2 px frame (the picker's selected border in both rows under the tile's top edge), the chosen toggle's fill reaching its edge, the boxes' sizes and the group's width as in Dusk all hold; the width Omarchy's own picture picker draws stays **unverified**. D68's table is replaced by the size group's exact offsets: each title has its control's top and height (±0 px), and "Rotation" and "0°", "GPU" and "Automatic" end their ink on the same row (±1 px).
- **Whether GTK's own theme changes anything else on the boxes around a control when focus becomes visible (D69):** at the points the check reads, 3 px outside each side of each box, nothing. With the old rule every changed point took the theme's accent, and with `:focus:focus-visible` no point changed, in Dusk, Snowday and both made-up themes. Inside the boxes, away from those points, it stays unread.

**The pictures, read after the final run** (both own themes and the two made-up Omarchy-like ones): each change shows as specified. D57's bars in the accent and marks in the muted colour, with one ring; D58's list card in each theme (the made-up theme's `[popups]` card, border and square corners); D59's square inner corners; D62's wrapped reason and notice and the middle-ellipsized GPU label; D66's inactive window with nothing dimmed; D67's picker frame on the chosen tile and the filled chosen toggle with no outline, the disabled Default Theme keeping D55's frames; D68's titles on their controls' text, the GPU hint under its title; S-1's dashes, reasons and lost reading; the Startup note and the Startup card in `configuration-startup`; both off screens with their dots; the not-available message alone; the banners' tints; the four theme switches, nothing kept or moved. After D69, S-9's and S-11's pictures show one ring each, on the focused control: the GPU tile and the Bar fall scale in Dusk and Snowday, the chosen tile (the accent outside the picker's frame) and the chosen 0° toggle in both made-up themes; no group, row, card, flow box or page around them has one. After the code review's two: S-11's chosen tile is framed 3 px in the picker's colour in both made-up themes, the focus ring outside it; S-15's Display page frames its chosen tile 3 px in the accent over the 2 px border and draws the other tiles' 2 px borders in the foreground at 0.28; its Configuration page shows the focused 180° toggle with no border of its own and D69's ring outside, the chosen 0° toggle filled with no border, and the open list with its 2 px accent border (`omarchy-fallbacks-gpu-list`). S-15's window is 10 px wider than S-11's, its tiles' 2 px borders, as the theme gives them.

**The focus ring found by the first build's pictures** (UIX-22): with keyboard focus shown, the app drew its 2 px accent ring around every box that holds the focused control as well, which S-9's and S-11's pictures showed and their checks missed, since they read only the pixel 2 px outside the focused control. GTK gives `:focus-visible` to the focus widget and to every ancestor (`synthesize_focus_change_events` and `gtk_window_set_focus_visible`, GTK 4.24.1), and the ring rule (since `33112d0`) asked for `:focus-visible` alone. The designer specified D69, and it is built in `12dfc03` (section 8, item 13), with the check that compares each box around the control with focus hidden and shown.

### Sub-phase 9 (2026-12-07): D71 to D75

**At each commit:** the commit guard passed `ea0db58`, `b90b019`, `1786c3f` and `3b59f56`. Each touches the design or code, so on each it ran the build, clippy with `--all-features` and `-D warnings`, `cargo fmt --check`, the documentation with warnings as errors, `cargo test --workspace` and the udev rules check. `cargo test --workspace` also ran by hand before each code commit, from 803 passed at `6dac911`: 813 before `b90b019` and 819 before `1786c3f` and `3b59f56`, each with 0 failed and 6 ignored, in 119 suites. Before `3b59f56`, clippy with `--all-features`, `cargo fmt --all --check` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items`, also ran by hand, all clean.

**The tests, by section 7's labels** (`crates/odc-app/src/theme/tests.rs` unless named; every theme in them is made up):

| Labels | Test |
|---|---|
| F1 to F11 | `every_form_omarchy_s_shell_takes_is_read` |
| R1 to R6 | `what_no_form_gives_is_refused_and_named` |
| S1 to S4 | `the_file_is_read_line_by_line_as_omarchy_s_shell_reads_it` |
| S5 to S7 | `later_lines_comments_and_quotes_read_as_in_omarchy_s_shell` |
| S8, S9, S15 | `numbers_and_lists_take_omarchy_s_shapes` |
| S10, S12 to S14 | `sections_marks_and_line_ends_read_as_in_omarchy_s_shell` |
| S11 | the property test `any_text_reads_and_names_its_problems_in_the_known_forms` |
| C1 to C3, C8, C10 | `a_reference_is_followed_to_its_colour` |
| C4 to C7, C9 | `a_chain_of_references_ends` |
| C11, C12 | `only_colours_follow_references` |
| K1 to K3 | `a_given_pressed_colour_fills_a_pressed_control` (D70's test (1), flipped) |
| K4, K5 | `a_missing_focus_colour_or_its_words_are_the_hover_colour` |
| K6, K7 | `a_missing_or_refused_border_is_its_state_s_colour` |
| K8, K10 | `a_missing_or_refused_alpha_is_omarchy_s_own_default` |
| K9 | `a_missing_focus_alpha_is_the_hover_one` |
| K11 | `a_missing_state_colour_is_the_theme_s_foreground` |
| K12, K13 | `without_shell_toml_or_its_controls_omarchy_s_own_defaults` (was `…_the_default_controls_in_the_theme_s_foreground`, the "not TOML" test) |
| K14 | `style_is_read_with_controls` |
| K15 | the own themes' tests, unchanged and passing |
| K16 | `each_missing_control_key_takes_omarchy_s_fallback_and_names_it` (was `…_takes_its_default_and_names_it`), `common::faint`'s no-problem-line check, and a token comparison (below) |
| D75, unit | `model::tests::unavailable::not_available_in_this_session`; `ui::tests::refusals_read_as_the_design_writes_them` |
| D75, weston | `tests/window.rs`: the new check `the_not_available_words_follow_the_session`; `banners_and_states_follow_the_design` (the remote words), `the_feedback_label` (both sessions) and `the_not_available_message_alone` (S-5 remote, S-16 local); `tests/announce.rs` and `tests/announce_atspi.rs`, the local words |
| D75, AT-SPI | `not_available` (remote session), `not_available_local` (new), `refused` (local words) |

D73 also changed what five of D71's tests and two older ones expect where D32's fallbacks or lines stood: `what_no_form_gives_is_refused_and_named`, `the_file_is_read_line_by_line_as_omarchy_s_shell_reads_it`, `numbers_and_lists_take_omarchy_s_shapes` (S15's alpha is Omarchy's 0.04), `sections_marks_and_line_ends_read_as_in_omarchy_s_shell` and the property test's known forms; `every_malformed_value_takes_the_default_and_never_reaches_the_css` and `a_light_theme_takes_the_light_defaults_and_gtk_s_light_scheme`.

**Each test failed first**, run against the code before its change, which was put back for the run and restored after it:

- **D71 and D72:** `b90b019`'s theme tests against `6dac911`'s reader: 10 failed. They were nine of the ten new tests and the changed "not TOML" test. The tenth, R1 to R6, passed: the old reader refused those forms already, so the test pins that the wider reader still does. Against the old reader the property test also found that a control character in a comment (`normal-color="" #` and a NUL) made the old reader call the whole file "not TOML"; the seed stays in `proptest-regressions/theme/tests.txt`.
- **D73:** today's theme tests against `b90b019`'s reader: 16 failed, the nine D73 tests and the seven changed ones above.
- **D75:** the model's unit test failed on the old words; the `refusal_text` test and `tests/window.rs` didn't build against the old code (`refusal_text` took two arguments; `View::NotAvailable` had no words). The AT-SPI scenarios weren't run against the old app, by the owner's rule of one display run at the end of a UI batch (2026-11-22); the words they expect are the ones the failing unit tests pin.

**K16, the made-up themes' tokens:** a temporary test, never committed, printed every token and line `theme()` gives for the made-up themes the tests use: the faint dark and light shells, `FALLBACK_SHELL` (S-15's third theme), the 3 px variant, and the weston theme test's dark and light themes, these two also without `shell.toml`. The output was identical before and after D71 and D72. After D73, only the two themes without `shell.toml` changed, as K13 asks: Omarchy's alphas, and the line ``shell.toml: missing; Omarchy's own defaults are used``.

**After the last change** (`3b59f56`, one run, the owner's rule):

- `cargo test -p odc-app --features weston-tests`: 239 passed, 0 failed, 1 ignored, in 24 suites (222 at `f2de0bd`: the 16 new theme tests, the lib's unit tests now 123, and the new window check, `window.rs` now 21). `config_page.rs` printed four GDK critical warnings, `gdk_seat_ungrab: assertion 'GDK_IS_SEAT (seat)' failed`, while its 19 checks passed. They aren't new: the same test, run the same day on `6dac911`'s code, printed the same four. They come from the headless weston, which has no seat.
- `cargo run -p odc-e2e -- --only app --require weston`: 31 of 32 checks passed. The 31 scenarios ran against the fake service and the fake systemd, with weston real, and include the new `not_available_local` (1.6 s; `not_available` 3.2 s, `refused` 3.7 s). `app_real` failed as expected (exit 1): the installed package's service runs without `--dev`, so it has no dev interface. It needs `--dev-interface` and the owner's password, and is deferred to Sub-phase 10.
- **The pictures, read** (`target/tmp/`):
  - S-15's three, `omarchy-fallbacks-display`, `-configuration` and `-gpu-list`, show what D74 says they show, unchanged: the chosen tile framed 3 px in the accent over its 2 px border, the other tiles' borders in the foreground at 0.28, the focused 180° toggle with D69's ring and no border of its own, the chosen 0° toggle filled, and the open list with its 2 px accent border. Their five checks passed.
  - S-5, `not-available-dusk` and `-snowday`: the remote words, as before.
  - S-16, `not-available-local-dusk`: "OpenDeepCool isn't allowed in this session" over the muted "The service refused this session. The journal says why.". The heading fits one line, and the window is as small as its message.
- The mockups weren't regenerated: no state or source of theirs changed, and `cargo test -p odc-mockups` passed in each workspace run.

**Where section 7 left a choice, as built:**

- **Widths' lines:** a missing `normal-border-width` or `selected-border-width` keeps D70's line, "the default theme's value is used", as D73's table says ("as D70"). The values, 1 px and 0, are Omarchy's.
- **`[controls]` and `[style]`:** a reference chain read from them starts at the key in the section that won, so a loop back to it is found. A `[controls]` or `[style]` header with no key under it counts as absent, as the grammar's "a section counts as present when the file gives at least one key in it" says.
- **`focus-color`'s words** are recognised in the key's own value, not at the end of a reference chain. A reference to a key whose value is `hover` is refused like any other value that is no colour.
- **A loop is found before the count:** a chain that comes back to a key within 16 references gets the loop's line; only a chain longer than that gets "more than 16 references".
- **Lowercasing** is Unicode's (`str::to_lowercase`), as JavaScript's `toLowerCase`. **Trimming** is JavaScript's `\s`: Unicode's White_Space without U+0085 and with U+FEFF, which `char::is_whitespace` alone wouldn't give.
- **Numbers** are checked against D71's shapes before Rust parses them. `f64`'s `FromStr` also takes `inf`, `NaN`, exponents and a leading `+`, so none of those can reach a value.
- **The problem lines' order** for `[controls]` is now the template's: the colours, then the widths, then the alphas. Each line's words are the design's.
- **For information, not a difference from the design:** a decimal channel or alpha so long that JavaScript reads it as Infinity (from about 309 digits) is 0 in Omarchy's shell, whose `clamp` gives the minimum for a number that isn't finite (`shell/Commons/BorderGeometry.js`, `clamp`, `padHex` and `canonicalColor`, read 2026-12-07). The app gives 255 and 1, as the design says ("255 when more", "1 when more"). No theme writes such a value.

**P10-05 holds** (the code review's Appendix A): the `:root` holds only numbers the reader computed, which every form test and the property test check; a chain ends (the loop and the 16-reference limit); NaN, infinities, alphas outside 0 to 1 or in quotes, and widths over 16 px stay refused. (Since the owner's answer of 2026-12-15, D77: an alpha in quotes is read as a number and one outside 0 to 1 is clamped, with a line; NaN, infinities and widths over 16 px stay refused, and the `:root` still holds only numbers.)

**Sources read for the build** (2026-12-07):

- MDN, Lexical grammar, white space and line terminators: <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Lexical_grammar>.
- MDN, Character class escape, `\s`: <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Regular_expressions/Character_class_escape>.
- Rust's standard library, read through Context7: `char::is_whitespace`, Unicode's White_Space (<https://doc.rust-lang.org/std/primitive.char.html#method.is_whitespace>); `f64`'s `FromStr` grammar (<https://doc.rust-lang.org/std/primitive.f64.html#impl-FromStr-for-f64>).
- Omarchy's packaged `shell/Commons/BorderGeometry.js` (`clamp`, `padHex`), by name, read-only. The designer's other sources are in section 12.

### Sub-phase 9 (2026-12-15): D76 to D80

Built and checked on 2026-12-16.

**At each commit:** the commit guard passed `84899f3`, `2cb8d28`, `8616992` and `d84b063`. Each touches the design or code, so on each it ran the build, clippy with `--all-features` and `-D warnings`, `cargo fmt --check`, the documentation with warnings as errors, `cargo test --workspace` and the udev rules check (on `d84b063`: 867 passed, 0 failed, 6 ignored; the udev check 2 files, 0 failures). `cargo test --workspace` also ran by hand before each code commit, from 830 passed at `872bc9b`: 840 before `2cb8d28`, 847 before `8616992` and 867 before `d84b063`, each with 0 failed and 6 ignored, in 119 suites. Clippy with `--all-features` ran by hand before each code commit too; it found `type_complexity` in three new tests and `cloned_ref_to_slice_refs` in one, each fixed before its commit (type aliases, `std::slice::from_ref`). Before `8616992`, `cargo deny --locked check`: advisories, bans, licenses and sources ok. Before `d84b063`, `cargo fmt --all --check` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, with and without `--document-private-items`: clean. `cargo run -p odc-guard -- history` at `d84b063`: 544 commits checked, 0 binary files in the tree.

**The tests, by the design's labels** (`crates/odc-app/src/theme/tests.rs` unless named; every theme, user's file and folder in them is made up):

| Labels | Test |
|---|---|
| A1 | `a_control_s_fill_takes_its_fill_alpha_in_place_of_the_colour_s_own` |
| A2 to A4 | `a_background_and_the_picker_s_frames_take_their_key_s_alpha` |
| A5 | `a_border_takes_its_colour_s_own_alpha_times_its_key_s` |
| A6 | `the_reading_key_decides_whether_an_alpha_is_replaced_or_multiplied` |
| A7 | `transparent_fills_black_at_the_key_s_alpha_and_draws_no_border` |
| A8, A9 | `a_colour_without_an_alpha_of_its_own_and_a_text_draw_as_before`; the whole-theme checks (`ROOT`, `sample`, the faint shells, `FALLBACK_SHELL`), unchanged and passing |
| D76's checks that change | `a_given_pressed_colour_fills_a_pressed_control` (0.22, not 0.8 × 0.22); `a_reference_is_followed_to_its_colour` (A6's fill at 0.04); `every_form_omarchy_s_shell_takes_is_read`, whose `in_both` now reads each form through `[controls] normal-border` and `[popups] border` at alpha 1.0, and whose new `in_fills` checks that each form fills at its fill alpha alone |
| B1, B2 | `an_alpha_outside_0_to_1_is_clamped_and_named` |
| B3 | `a_quoted_alpha_is_read_as_a_number` |
| B4 | `an_alpha_that_is_no_finite_number_is_refused`; `every_malformed_value_takes_the_default_and_never_reaches_the_css` (P10-05's `assert_only_written_values`, with `"0.5;} * { color: red"`); `a_non_decimal_integer_is_finite_up_to_javascript_s_bound` |
| B5 | the widths' tests and the decimal `rgba(…)` checks, unchanged and passing |
| B6 | `numbers_and_lists_take_omarchy_s_shapes` (D71's S9) and `a_missing_or_refused_alpha_is_omarchy_s_own_default` (D73's K10) |
| B7 | the property test `any_text_reads_and_names_its_problems_in_the_known_forms`, its `known_form` widened; the new `any_text_in_both_files_reads_and_names_its_problems_in_the_known_forms`, both files |
| U1 to U11 | `a_user_s_key_takes_the_theme_s_place`, `a_user_s_key_the_theme_lacks_is_read`, `a_theme_s_key_the_user_lacks_keeps_its_value`, `each_section_takes_the_user_s_keys`, `references_reach_across_the_two_files`, `controls_and_style_are_read_across_the_two_files`, `the_user_s_font_and_spacing_change_nothing`, `a_user_s_refused_value_is_named_under_its_own_label`, `an_empty_user_s_file_merges_nothing`, `missing_keys_and_sections_are_judged_on_the_merged_keys`, `without_the_theme_s_file_the_user_s_values_apply_over_omarchy_s_defaults` |
| D79 at `theme_of` | `a_shell_toml_that_can_t_be_read_takes_omarchy_s_defaults_and_says_why`; `a_user_s_file_that_can_t_be_read_merges_nothing` |
| R4 for the theme's two files | `ui/omarchy.rs`: `a_fifo_or_a_folder_in_a_file_s_place_is_refused_and_the_read_returns`, `at_most_1_mib_and_one_byte_are_read`, `a_file_over_1_mib_is_refused`, `a_file_that_isn_t_utf8_is_refused`, `a_file_the_system_refuses_is_named_in_its_words` (skipped where a mode-000 file can be read, as by root), and `a_link_is_followed_and_one_that_names_nothing_is_missing` (a theme's `shell.toml` that is a link) |
| R1 to R5 | `ui/omarchy.rs`: `the_user_s_file_is_read_only_while_the_system_s_theme_is_followed`, `without_colors_toml_the_user_s_file_is_never_opened`, `the_user_s_file_may_be_a_link`, `the_user_s_file_is_refused_as_the_theme_s_are`, `the_user_s_folder_is_watched_while_followed` |
| The flags | `flags.rs`: `omarchy_config_is_a_test_s_flag_like_the_others`; `main.rs`: `the_user_s_folder_is_the_flag_s_or_home_s_and_no_other_test_s` |
| W1, W2, W3, W5 | `tests/theme.rs`: `the_user_s_shell_toml_created_edited_and_removed_within_1_s` |
| W4 | `tests/theme.rs`: `a_theme_switch_keeps_the_user_s_keys` |
| W6 | `tests/theme.rs`: `the_user_s_file_is_read_only_while_the_system_s_theme_is_followed` |
| W7 | `tests/theme.rs`: `the_user_s_folder_created_later_is_found` |
| W8 | `tests/theme.rs`: `a_linked_user_s_file_is_followed` |

The new tests are 10 in `2cb8d28`, 7 in `8616992` and 20 in `d84b063` (37 in the library and the program), with 5 new checks in `tests/theme.rs`, which now has 8.

**Each test failed first**, run against the code before its change, which was put back for the run and restored after it:

- **D76 and D77:** the theme tests against `84899f3`'s code: 12 failed, 41 passed. The 12 were the seven new tests for A1 to A7 and B1 to B3 and the five changed ones (D76's three, S9 and K10). The A8 and A9 test, B4's, the changed malformed-value test and the property test passed: they pin what stays, the refusals, a colour without an alpha of its own and text. `a_non_decimal_integer_is_finite_up_to_javascript_s_bound` doesn't build against the old code (`js_number` is new). After the change, 54 of 54.
- **D79:** against the old `load`, 4 of the 5 reading tests that can run on it failed: the FIFO one at its 10 s limit (the old read blocked), the size, the UTF-8 and the mode-000 ones. The link test passed, pinning what stays. `at_most_1_mib_and_one_byte_are_read` tests the new `bounded` and the `theme_of` test the new `Contents`, so neither builds against the old code.
- **D78**, with one part of the change undone at a time:
  - the user's text parsed and dropped, not merged: 12 of the library's theme and reader tests failed (147 passed): U1 to U6, U8, U10, U11, R1, R3 and R4. U7, U9 and the user's refused-file test passed, pinning that nothing is merged from such a file;
  - the user's label written `shell.toml:`: 5 failed (U5, U8, U11, R4 and the user's refused-file test);
  - missing keys and sections named even when the theme's file is missing or refused: 9 failed;
  - in the weston theme suite: with the hook called after `apply_theme`, the order section 7 warns of, W6 failed at its check that the window holds the user's key at once; with the user's folder left unwatched, W1 failed, "the file created: not within 5 s"; with `link_folders` returning nothing, W1 to W7 passed and W8 failed, "the linked file edited: not within 5 s". Restored, the suite passed 8 of 8 (W1 to W5's check in 2.9 s, W6's in 1.9 s).
  - The flags' and `config_dir`'s tests don't build against the old code, which had no such flag.

**After the last change** (`d84b063`, one run on 2026-12-16, the owner's rule of 2026-11-22):

- `cargo test -p odc-app --features weston-tests`: 281 passed, 0 failed, 1 ignored, in 24 suites (239 at `2f0c098`: the 37 new tests and the 5 new checks). Its output had the four `gdk_seat_ungrab` critical lines (`config_page.rs`) and the six portal warnings known at `2f0c098`, none new.
- `cargo run -p odc-e2e -- --only app --require weston`: 31 of 32 checks passed, with weston real (`app_theme` 5.0 s). `app_real` failed as expected: "opendeepcool.service runs without --dev: no dev interface". It needs `--dev-interface` and the owner's password, and is deferred to Sub-phase 10. `odc-e2e` and `odc-ui-e2e` needed no change: every app they start is given `--omarchy-state` and `--frame-log`, test flags, so it reads no user's `shell.toml`; the weston checks hand `LiveTheme` made-up folders.
- **The pictures, read** (`target/tmp/`): S-15's three (`omarchy-fallbacks-display`, `-configuration` and `-gpu-list`), the faint dark and light themes' Display and Configuration pages, `backdrop-transparent-omarchy` and `gpu-list-omarchy-dark` show what they showed before, as D80 says: the chosen tile framed 3 px in the accent over its 2 px border, the other tiles' borders in the foreground at 0.28, the focused 180° toggle with D69's ring and no border of its own, the chosen 0° toggle filled, the open list in its frame, as on 2026-12-07. Their pixel checks passed. No made-up theme in them has a fill, background or frame with an alpha of its own, so D76 changes none of them.
- The mockups weren't regenerated: no state or source of theirs changed, and `cargo test -p odc-mockups` passed in each workspace run.

**D65's local check** (2026-12-16): written again from this section's description of 2026-12-02 (the first file lived in an earlier session's scratch folder and is gone), kept outside the repository, copied into `crates/odc-app/tests/` for each run and deleted right after it, never staged or committed (rules 12 and 14). It reads the installed stock themes through Omarchy's own scripts: each theme's colour table from `omarchy-theme-color --all`; the template `default/themed/shell.toml.tpl` rendered as `omarchy-theme-set-templates` renders it (`{{ key }}`, `mix` and `shell_gradient`, with no `{{` left in any file); each `shell.<section>.toml` a theme ships put in its section's place (tokyo-night's `shell.lock.toml`, `[lock]`); then `colors.toml` and the rendered file given to `theme()`. Two runs, the second printing four decimals:

- 24 theme folders, 24 with a `colors.toml`: **0 problem lines**;
- every token as given: the nine `colors.toml` keys; `[controls]`' colours at the template's alphas (0.04 and 0.4, 0.08 and 0.25 twice, 0.18 and 1.0, pressed 0.22) and its widths; `[tooltip]`'s background at 0.97 and `[popups]`' at 1.0, their text and their borders, which are the first colour of `hyprland_active_border` with its own alpha in the three themes that set it (hackerman, last-horizon, solitude) and the foreground or the accent elsewhere; D67's three. No stock theme's fill, background or frame has an alpha of its own (only those three gradients do, and borders read them), so D76 changes no stock theme's figure, and D77 none either (the template writes bare alphas from 0 to 1);
- **anduril-bluechip, from the code:** pairs 1 to 15 are 13.28, 11.52, 2.40, 2.08, 7.84, 6.80, 5.14, 4.46, 3.49, 9.02, 7.34, 8.67, 2.91 / 2.95, 2.96 and 4.39. Each is the designer's hand figure at the table's precision, so **no figure of its row changes** and its marks stand (Appendix B);
- **the other 23 rows:** every figure equals the code's at the table's precision, as on 2026-12-02;
- **pair 12's rounding, for information:** the table's pair 12 is the unlit dot blended unrounded, the method of the 2026-12-02 check and of the designer's figures for anduril-bluechip. The preview draws `Tokens::unlit()`, the same blend rounded per channel (`ui/preview.rs`), which moves the last digit by one step in five stock themes: lumon 7.7, nord 5.5, ristretto 6.9, tokyo-night 5.5 and vantablack 12.3, the hand figures the 2026-12-02 check replaced. anduril-bluechip's is 8.66 with it, 8.7 either way. None is near its 3:1 need, and the table stays on its method.

**Where section 7 left a choice, as built:**

- **The `O_NONBLOCK` flag's source:** `rustix::fs::open` with `OFlags::RDONLY | NONBLOCK | CLOEXEC`, the `OwnedFd` it returns made a `File`, rather than std's `OpenOptionsExt::custom_flags` with the flag's value from rustix: the open and its flags come from one API, and rustix's `Errno` becomes an `io::Error` with the system's words.
- **The file outcome:** `theme::Contents` (`Missing`, `Refused(why)`, `Text`), handed to `theme_of(colors, shell, user)`; `theme(colors, shell)` stays, for the tests. Only `NotFound` is missing; every other error is refused in the system's words.
- **The hook:** `LiveTheme::follow` installs it on the window (`Window::on_follow_system`), holding the theme weakly, rather than `main.rs` setting it after `follow`, which section 7 suggested: the theme that owns the user's folder wires it, and nothing in `main.rs` can forget it. `Window::state()` calls it when `UseSystemTheme` changes, before `apply_theme`, and it returns the tokens without calling back into the window.
- **An alpha's text:** a quoted alpha of white space alone reads 0 through the raw value, while `Shell::get` keeps white space alone as missing for colours and widths. A `0x`, `0o` or `0b` integer is read exactly, bit by bit, and refused as Infinity only from JavaScript's bound (2^1024 less 2^970). The decimal shape is checked by its characters before Rust's parser, and −0 becomes 0.
- **A border read through a fill's helper:** `every_form_omarchy_s_shell_takes_is_read` keeps its forms; `in_both` reads them through borders at alpha 1.0, where a colour's own alpha still shows, and `in_fills` through the fills.
- **Links:** a chain of links from the user's `shell.toml` is followed to at most 40, as many as the kernel follows in one path (path_resolution(7)), each target's folder resolved by the system (`canonicalize`) and watched once, the nearest existing one while it is missing.
- **The flag:** `config_dir` lives in `main.rs`, a pure function of the flags and `HOME`'s value, tested with made-up paths.

**P10-05 holds** (D77 widens it as the owner answered): the `:root` holds only numbers the reader computed, an alpha included, which B4's injected text and both property tests check; the user's values reach the CSS only as such numbers; the user's file is read with the theme's limits (D79) and only while the system's theme is followed; a chain of references across both files ends at a loop or at 16 (U5); NaN, the infinities and widths over 16 px stay refused.

**Section 10's points, as the build found them:**

- **No frame without the user's keys:** settled. The window applies the theme with the user's keys first: W6 reads the tokens it holds right after "Use system theme" is turned on, before the main loop runs, and the hook called after `apply_theme` fails that check (above).
- **The kernel's link limit:** 40, read in path_resolution(7) on 2026-12-16 (below).
- **Still unverified, on Omarchy's side and unchanged by the build:** what its shell draws for a missing control border whose state colour has an alpha of its own; whether its shell sees an edit of a file a linked `~/.config/omarchy/shell.toml` names; whether the behaviours not named on 2026-12-07 are new.

**Sources read for the build** (2026-12-16):

- rustix 1.x, read through Context7: `rustix::fs::open` (<https://docs.rs/rustix/latest/rustix/fs/fn.open.html>), `OFlags` (<https://docs.rs/rustix/latest/rustix/fs/struct.OFlags.html>), `From<Errno> for io::Error` (<https://docs.rs/rustix/latest/src/rustix/io/errno.rs.html>), and, for the FIFO test, `mknodat` and `CWD` (<https://docs.rs/rustix/latest/rustix/fs/fn.mknodat.html>, <https://docs.rs/rustix/latest/rustix/fs/constant.CWD.html>).
- Rust's standard library, `f64`'s `FromStr` grammar: <https://doc.rust-lang.org/stable/std/primitive.f64.html>.
- path_resolution(7), Linux man-pages 6.20: <https://man7.org/linux/man-pages/man7/path_resolution.7.html> ("the maximum number of symbolic links that will be followed while resolving a pathname is 40").
- For D65's local check, Omarchy's package by name, read-only: its `omarchy-theme-color`, `omarchy-theme-set-templates` and `omarchy-theme-set-glass` scripts (the last touches no `shell.toml`), `default/themed/shell.toml.tpl`, and the 24 stock themes' folders. The designer's sources, fifo(7) and open(2) included, are in the design and in section 12.

## 10. Remaining concerns and recommendations

- **Still unverified after the tests and the code review** (section 9; the code review's Appendix A):
  - tooltips' pixels: no check hovers; the unit and stylesheet checks pin the tokens and the rules. Whether the `:root` tokens reach a tooltip's own surface is settled by source, not by pixels: in GTK 4.24.1 the tooltip window, CSS name `tooltip`, is made a child of its native with `gtk_widget_set_parent` (`gtktooltip.c`, `gtktooltipwindow.c`), so its CSS node is under the window's and inherits the tokens (the code review, read 2026-12-02);
  - a real loss of window focus (D66): the in-process weston has no seat, so S-14 sets GTK's backdrop state on the window. The code review found that GTK sets that same flag (`ensure_state_flag_backdrop`, GTK 4.24.1) once the compositor reports the window unfocused, so only the compositor's part stays untested.
- **Settled by the code review and the designer's reading of Omarchy's packaged shell** (2026-12-02): a `[popups]` without `border-width` draws in Omarchy's dropdowns at `[controls]` `normal-border-width` (`Ui/Dropdown.qml:30`), which D70 now follows (1 px in every stock theme, as before); the picture picker's frame is 3 px when chosen and 1 px otherwise (`plugins/image-picker/ImagePicker.qml:834–835`; lines 63–64 and 1012–1013 in the shell read on 2026-12-15, the widths the same), which D67's revision now draws.
- **Settled by the tests** (section 9), no longer open: GTK 4.24's theme rules, read again in 4.24.1's own source and confirmed by the window checks (the marks, the bar, the one ring on the trough, the list's rows, the classic scrollbar), which also found the list view's own background (D58's `popover listview` rule); the GPU list's popover renders in the headless session (S-8); the header bar doesn't, since the tests' kiosk shell fullscreens the window, so S-7 checks the gear instead; GTK's own `:backdrop` rules dim or recolour nothing in S-14's picture.
- **Not changed, by the owner's rules:** hints, warning text and the accent under each Omarchy theme as the theme gives them (D65: UIX-01 to UIX-03), a chosen toggle's label in two themes (UIX-16), control borders and hover (`shell.toml`'s alphas, UIX-17); WCAG 2.2.2 (no pause control, D5); Glassy's weaker contrast over a bright or dark backdrop (the design's bounds table: the user's choice).
- **Not followed, by rule 14:** Omarchy's floating workspaces make every window on them opaque (`1.0 override`); the app draws its own alpha and can't know its workspace without asking the compositor, so it stays see-through there, as a terminal's own see-through background does under Glassy. Under Transparent the difference is 1.5 to 4 per cent of the backdrop.
- **Sizes, answered:** Omarchy's `shell.toml` also gives its shell's type root and spacing (`[font]`, `[spacing]`). The owner confirmed on 2026-12-01 (plan D13) that the rule covers colours, transparency and opacity, not the theme's font or spacing: the app keeps the system font and its own spacing, and both sections stay unread.
- **D67 and D68, as measured** (section 9): D67's 2 px frame (the picker's selected border in both rows under the tile's top edge), the chosen toggle's fill reaching its edge (`background-clip: border-box`), the boxes' sizes and the group's width as in Dusk all hold, and a border with an alpha shows over the control's own fill, as GTK paints it. D68's titles each have their control's top and height (±0 px), and "Rotation" and "0°", "GPU" and "Automatic" end their ink on the same row (±1 px); the GPU row grows 11 px and the page with it, which is intended (D68's acceptance (5)). The picker's width, unverified then, is 3 px (above), and D67's revision draws it.
- **D70's widths, by D13:** a part's width (the tooltip's, the list card's) is followed; a state's width only as on or off, since any other change of a border's width resizes a GTK control on hover or focus. Under an Omarchy theme whose own `shell.toml` gives a hover or focus width other than 0 and other than the normal one, the app's border stays the normal width where Omarchy's is that width: no stock theme does.
- **D69, the focus ring,** found by the same pictures (section 9), is specified in section 7; its check compares each picture with focus hidden and shown, so a ring on any box around the focused control fails it.
- **Two stock themes have no visible cards** (last-horizon and solitude set `lighter_background` equal to `background`): the page reads as rows on one ground. The theme's choice; nothing to fix.
- **`osaka-jade`** had no `colors.toml`, so the app found no Omarchy theme there and used its own by the desktop's preference, the designed fallback. **Corrected on 2026-12-15:** Omarchy no longer ships osaka-jade (its repository, branch `quattro`, <https://github.com/omacom/omarchy/tree/quattro/themes>, read 2026-12-16, and the installed themes, read 2026-12-15), and every one of its 24 stock themes has a `colors.toml`, anduril-bluechip, new, included. No stock theme takes that path any more; a made-up test covers it (D80, R2: a theme folder with other files and no `colors.toml` is no Omarchy theme, and the user's own `shell.toml` beside it is never read).
- **The own dark theme's chosen tile** differs from an unchosen one by a 1.3:1 fill step and a hue shift of its border (1.5:1 between the two borders); its accent border is 6.3:1 on the ground, which is what WCAG asks. The owner accepted Dusk as built; no change.
- **For later:** a typeface of the app's own (rule 7) and a theme-source setting stay after v1, as the design says.

**Sub-phase 9 (2026-12-07):**

- **Settled by the owner's answers of 2026-12-04** (plan D14): a theme's own `shell.toml` is read as Omarchy's shell reads it, its colour forms and references (D71, D72: UIX-25) and its `[controls]` fallbacks (D73: UIX-24, Q-UIX-5) included. Every fallback value of Q-UIX-5 was checked again in Omarchy's packaged shell and holds; three it didn't list are added (`focus-color`'s words, `[style]`, the defaults without the file or section). No stock theme changes: Omarchy's template writes every `[controls]` key but `pressed-color`, all in quotes, and only tokyo-night ships a section of its own, `[lock]`, which the app doesn't read (`omarchy-theme-set-templates`, read 2026-12-07). How a theme leaves keys out is now clear: by shipping its own `shell.toml`, which Omarchy then doesn't render from the template, or a `shell.controls.toml`, which replaces the whole section.
- **Not followed, the design's own choices** (each in the design's answers section, with its reason): Omarchy's narrower set per reader (the app takes one set for every colour key); a border Omarchy draws as an invalid colour for a word it can't read or a broken chain (the app takes the fallback and writes a line); a gradient drawn as one (its first colour, as before); a `#` value of another length, and a colour name in a text key, which Omarchy hands to Qt (refused); a chain of more than 16 references (refused, a bound on the work a file can ask for; Omarchy follows until a key repeats); a malformed decimal alpha (Omarchy's 0, the app's refusal); a decimal alpha's rounding to a byte (under 1/510).
- **Not followed, kept by owner decisions:** the owner's question Q-UIX-6 below (a colour's own alpha, decisions log D39; an alpha outside 0 to 1 or in quotes, P10-05; the user's own `shell.toml`, not read). **Answered on 2026-12-15** (plan D15): followed since, D76 to D78.
- **For information, not asked:** for a missing `colors.toml` key, Omarchy's shell falls back to `color0`, `color7`, `color4`, `color8` and `red` or `color1` (`Color.qml`, `loadColors`, which reads `#RRGGBB` only); the app takes OpenDeepCool's own theme's value (the design's Fallback rules). Omarchy's templates fill their own placeholders otherwise, and they weren't read, so there is no one Omarchy fallback to follow; no stock theme leaves a key out.
- **Newly unverified:** what Qt makes of a `#` value of another length or a colour name in a text key (the app refuses both either way); whether polkit's idea of the session at the PC ever differs from logind's `Active` and `Remote`, for example for a session without a seat (polkit's source wasn't read): the app then shows D75's local words, which stay true.
- **For the orchestrator, outside this report's files:**
  - `docs/spec/dbus.md`'s error table gives `NotAuthorized` as "polkit refused the caller, or didn't answer within 5 s", but the service also returns it for `Watch()` and `WatchFrames()` when the bus doesn't say whose the caller is (`crates/odc-service/src/dbus.rs`, `add_watch`), and for a call with no sender (`sender`). D75's words hold for every case.
  - The entry-points table of `docs/prp/solution-reviews/project-overview.review.md` ("Theme values outside Omarchy's formats → the default colour") predates D71 to D73: the security follow-up may want it to name the line reader, the wider forms, the references with their 16 limit, and the clamped channels.

**Sub-phase 9 (2026-12-15):**

- **Settled by the owner's answer of 2026-12-15** (plan D15, Q-UIX-6, each as recommended): a colour's own alpha follows Omarchy's shell kind by kind (D76), an alpha is read as Omarchy's readers read it, clamped with a line (D77), and the user's own `~/.config/omarchy/shell.toml` is merged over the theme's and watched, only while the Omarchy theme is followed (D78). The change of scope is one more file the app reads, the user's own, never written. While specifying it, the designer found that the theme's files are read whole and unguarded (UIX-27), so all three files now share one bounded reading (D79). No stock theme, picture or mockup changes (D80).
- **What changed in Omarchy's shell since 2026-12-07** (its package, read 2026-12-15, the alpha readers again 2026-12-16): every function the 2026-12-07 reading cites reads as it did, so D71 to D73 stand and Q-UIX-6's three differences were as described. The picture picker's frame widths moved within `shell/plugins/image-picker/ImagePicker.qml` (lines 834–835 then, 63–64 and 1012–1013 now; still 3 px and 1 px). Read this time and not named on 2026-12-07 (whether each is new is unverified, as the older shell is no longer installed): the theme's `colors.toml` and `shell.toml` read once at the shell's start, a theme switch pushed through the shell's IPC (`shell/shell.qml`, `applyTheme`), and the user's `shell.toml` the one file it watches (`userShellFile`, "absent by default"); `loadColors`' `warning` key, from `yellow` or `color3`, and its splash keys; the `notifications`, `menu`, `polkit` and `lock` surfaces. None is a key the app reads.
- **The stock themes, corrected:** still 24; osaka-jade gone and anduril-bluechip new; every one with a `colors.toml` holding each key the app reads; none ships a `shell.toml`, and tokyo-night's `shell.lock.toml` is the lock screen's, which the app doesn't read. anduril-bluechip's contrast was computed by hand with the code's method (WCAG 2's luminance with the 0.03928 threshold, its blends unrounded, `--disabled` rounded per channel as `Tokens::disabled()` rounds it) from its `colors.toml`, read installed and in Omarchy's repository (the same values), and the template's alphas: its row is in Appendix B, and D65's local check computes it from the code at the build (section 7). It changes no range: its hints are 2.1:1 on the card and fainter than its disabled text, as in 19 of the 23 others; its warning text, accent and chosen toggle's label meet their bars; its control borders are under the design's own 3:1 bar (2.9 and 2.95), as in 19 others. The counts become: hints under 4.5:1 in all 24, fainter than the disabled text in 20, D55's order holding in 4 of 24; the warning text and accent counts unchanged (7, and 4).
- **The remaining concerns:**
  - **A missing control border whose state colour has its own alpha:** what Omarchy's shell draws is unverified (`controlSpec` turns the colour into text through Qt and reads it back with `canonicalColor`, which takes `#RRGGBBAA`; if Qt writes `#AARRGGBB`, the channels shift). The app multiplies the colour as read; no stock theme has such a colour.
  - **A link at `~/.config/omarchy/shell.toml`:** whether Omarchy's shell sees an edit of the file it names is unverified (Quickshell's `FileView` documentation doesn't say); the app watches the target's folder, so it does.
  - **No frame without the user's keys** when "Use system theme" is turned on depends on the order in which the window takes the fresh tokens; W6 checks it, and the design leaves the hook's form to the implementer.
  - **The window's own opacity, Omarchy's Window Opacity,** comes from Omarchy's two toggle files, which D79 doesn't cover and needn't: the app only asks whether each is a plain file (`window_style.rs`, `is_file`, read 2026-12-16) and reads none of their contents, so a FIFO there is simply not a file and blocks nothing.
- **For the orchestrator, outside this report's files** (the design names each for the implementer): AGENTS.md's "Omarchy 4 theming" line under Verified facts; the README's paragraph on the app and its flags (six test flags, `--omarchy-config`, the user's own `shell.toml`); the "Phase 12 update" of `docs/prp/solution-reviews/project-overview.review.md`, its settings app lines (the tests' six flags; "alphas outside 0 to 1 … are refused" no longer true; the user's file merged and bounded reads). **The PRD's Technical Approach, Theme** (its two `shell.toml` lines, which name only the theme's file) is the orchestrator's to bring in line if plan D15's change of scope should show there too. The design's "What Omarchy does, read on 2026-11-22" (its Window opacity section) names Omarchy's install folders, written before this round's rule against them; this round didn't touch it.

**Sub-phase 9 (2026-12-15), as built on 2026-12-16** (section 9):

- **No frame without the user's keys:** settled. `LiveTheme::follow` installs the hook on the window, `Window::state()` calls it before `apply_theme`, and W6 finds the user's key in the first theme the window applies; with the hook called after `apply_theme`, W6 fails.
- **The lines outside this report's files:** done in `d84b063`, as the brief asked: AGENTS.md's "Omarchy 4 theming" line, the README's paragraph, the project overview's "Phase 12 update" and the PRD's Technical Approach, Theme, citing plan D15. The design's "What Omarchy does, read on 2026-11-22" is unchanged.
- **Pair 12's rounding** (Appendix B), for information: the table gives the unlit dot blended unrounded, while the preview draws it rounded per channel, so five stock themes' figures differ by one step in the last digit, none near the 3:1 need. Nothing in the app changes; which figure the table gives is the designer's to choose.
- **Still unverified,** on Omarchy's side: the missing control border whose state colour has an alpha of its own, and a link at `~/.config/omarchy/shell.toml`, as above.

### Questions for the owner

| # | From | Question | Recommendation |
|---|---|---|---|
| Q-UIX-1 | UIX-16 | Under two stock Omarchy themes, a chosen toggle's label (`--fg` on the selected fill, alpha 0.18 from `shell.toml`) is 4.35 and 4.38:1, under WCAG's 4.5. Should the app lower that alpha until the label reads? | **Answered on 2026-12-01** by the owner's rule (plan D12; D65): no, the selected fill keeps `shell.toml`'s alpha |
| Q-UIX-2 | UIX-15 | D28 hangs every control from its title's top, so a title stands about 8 px above the text of the button group or dropdown beside it. Should those rows align the title's first line with the control's text instead, the switches and scales staying top-aligned as you asked? | **Answered on 2026-12-01** (plan D13): yes, the switches and scales staying top-aligned. Built as D68 |
| Q-UIX-3 | UIX-01 to -03 | Confirm D56, the contrast floors that changed how hints look under every stock Omarchy theme, or revert it | **Answered on 2026-12-01** by the owner's rule: D56 isn't kept; it is withdrawn before it was built |
| Q-UIX-4 | UIX-21 | Under an Omarchy theme the app frames a chosen mode tile or toggle in the theme's accent. Omarchy's own controls show a chosen state by a stronger fill and no border (`shell.toml` `[controls]`: `selected-border-width = 0`), and Omarchy's picture picker frames a chosen picture in the accent with the others in a faint foreground line (`[image-picker]`). Under your rule of 2026-12-01, which should the app show? (a) each kind as Omarchy draws it: a tile as its picture picker, a toggle as its controls; (b) Omarchy's controls for both, so the chosen mode differs from the others only by its fill and a missing outline (about 1.5:1 in a theme like nord); (c) the accent frame on both, as built | **Answered on 2026-12-01** (plan D13): (a), each kind as Omarchy draws it. Built as D67 |
| Q-UIX-5 | UIX-24 (the code review's CRV-04; asked 2026-12-02) | For a theme that ships its own `shell.toml` and leaves `[controls]` keys out, the app falls back as decisions log D32 decided on 2026-11-06: a pressed control fills in `normal-color` when the theme gives no `pressed-color`, a missing colour key takes the theme's foreground, a missing alpha OpenDeepCool's own theme's. Omarchy's shell falls back otherwise (`Style.qml`, `Border.qml`): a missing `pressed-color` takes the hover colour (`hover-cursor-color`), a missing border colour its state's colour (`normal-color`, the hover, focus or selected colour), a missing focus colour or alpha the hover one, and a missing alpha Omarchy's own default (fills 0.04, hover 0.08, selected 0.18, pressed 0.22; borders 0.4, hover 0.25, selected 1.0). Under your rule of 2026-12-01, should the app fall back as Omarchy's shell does? D32's choices stand until you answer. No stock theme leaves a key out, and in Omarchy's template `normal-color` and `hover-cursor-color` are both the foreground | Yes: such a theme then looks the same in the app as on Omarchy's own surfaces, which is what D12 asks, and D70 and D67 already do this for the keys that were the designer's own (`[popups]`, `[tooltip]` and `[image-picker]`). Low priority, alongside Q-CRV-1 in Sub-phase 9. **Answered on 2026-12-04** (plan D14, "all as recommended", with Q-CRV-1): yes. Specified on 2026-12-07 as D73 (and D71, D72 for Q-CRV-1) |
| Q-UIX-6 | UIX-24, UIX-25 (asked 2026-12-07) | After D71 to D73, three places remain where a theme's own `shell.toml` is drawn differently from Omarchy's shell, each kept by one of your decisions. **(a)** A colour's own alpha (`#RRGGBBAA`, `rgba(…)`, `0xAARRGGBB`): Omarchy's shell replaces it with the key's `-alpha` in a fill (a control's fill, a list's or a tooltip's background) and in the picker's frames (`Util.alpha`), and multiplies the two in a border (`canonicalColor`); the app multiplies them everywhere (decisions log D39). **(b)** An alpha outside 0 to 1, or written in quotes: Omarchy's shell clamps the first (1.5 is 1) and reads the second as a number (`"0.5"`); the app refuses both (P10-05), so the key takes its fallback. **(c)** The user's own `~/.config/omarchy/shell.toml`, which Omarchy's shell reads over the theme's, the user's keys winning, and watches live (`Color.qml`, `mergeShell`); Omarchy itself writes only `[font]` there (`omarchy display text size`), and a user may add any section by hand; the app doesn't read it. Should the app follow Omarchy in each? No stock theme is affected by any of the three | (a) yes, kind by kind; (b) yes, with a line for a clamped value; (c) yes, read and watched under an Omarchy theme and merged the same way, which is one more file the app reads, so a change of scope for you to decide. Each is low priority: until you answer, each stays as built. **Answered on 2026-12-15** (plan D15, the tracking file's Q15: each as recommended, (c) with the change of scope). Specified on 2026-12-15 as D76 (a), D77 (b) and D78 (c), with D79 (how the three files are read, UIX-27) and D80 (no stock theme, picture or mockup changes) |

## 11. Git commit information

On branch `phase-12-deep-review`, in the designer's order, each decision's design text first and its code with its tests next; the regenerated mockups go with their design commit. The first build ends with the report's first commit; the designer's second revision of 2026-12-02 follows it, its corrections of what was built first, then D69's design text and fix, and the report. After Sub-phase 8's commits (`de55170` to `f563308`), the code review's two UI changes: their design text with the mockups, D67's revision, D70, and the report last. Nothing is pushed (the guideline, section 7).

| Commit | Decision | Message |
|---|---|---|
| `3ba2945` | D57 | docs: Phase 12 UI/UX, the design draws the scales' marks, bar and focus ring in the theme's tokens |
| `e038b47` | D57 | fix: Phase 12 UI/UX, the scales draw their marks, bar and focus ring in the theme's tokens |
| `4ab3eda` | D58 | docs: Phase 12 UI/UX, the design draws GTK's own parts in the theme's tokens, and an Omarchy theme's tooltips and open list as it gives them |
| `e37e98a` | D58 | fix: Phase 12 UI/UX, tooltips, the open list and the scrollbars draw in the theme's tokens, an Omarchy theme's from its own shell.toml |
| `c95832e` | D59 | docs: Phase 12 UI/UX, the design rounds only a row of linked toggles' two outer corners |
| `7039ef3` | D59 | fix: Phase 12 UI/UX, a row of linked toggles rounds only its two outer corners |
| `1383664` | D60 | docs: Phase 12 UI/UX, the design announces Refreshed, a cooler banner and the lost reading to screen readers |
| `a893ace` | D60 | fix: Phase 12 UI/UX, screen readers hear Refreshed, a cooler banner and the lost reading |
| `185291f` | D61 | docs: Phase 12 UI/UX, the design names the Rotation and unit groups and describes the dimmed Use system theme switch |
| `42d9d43` | D61 | fix: Phase 12 UI/UX, the Rotation and unit toggles are named groups and the dimmed Use system theme switch says why |
| `ff47cf3` | D62 | docs: Phase 12 UI/UX, the design keeps three more texts from widening their control or column |
| `14788c6` | D62 | fix: Phase 12 UI/UX, a long reason, notice or GPU label no longer widens its column or control |
| `8c4e542` | D63 | docs: Phase 12 UI/UX, the design's text says what is built |
| `7fa2584` | D63 | refactor: Phase 12 UI/UX, the stylesheet loses a rule no widget can match |
| `9921659` | D65 | docs: Phase 12 UI/UX, the design and the spec show a system theme as it gives its colours, transparency and opacity |
| `4b3b28c` | D65 | docs: Phase 12 UI/UX, three comments no longer say the disabled colour is weaker than any theme's muted |
| `0bdb617` | D66 | docs: Phase 12 UI/UX, the design and the spec follow three of Omarchy's values the app replaced |
| `3c72d72` | D66 | fix: Phase 12 UI/UX, an Omarchy theme's inactive see-through window and missing selection follow Omarchy's own values |
| `62a5db4` | D67 | docs: Phase 12 UI/UX, the design draws a chosen tile and toggle under an Omarchy theme as Omarchy draws each kind |
| `526e532` | D67 | fix: Phase 12 UI/UX, under an Omarchy theme a chosen tile and toggle look as Omarchy draws each kind |
| `f0b9ae5` | D68 | docs: Phase 12 UI/UX, the design lines a row's title up with the text of the buttons or dropdown beside it |
| `b688ad8` | D68 | fix: Phase 12 UI/UX, a row's title stands on the text of the buttons or dropdown beside it |
| `fe9e5e9` | D64 | docs: Phase 12 UI/UX, the design lists a picture of every page and state, in both own themes and two Omarchy-like ones |
| `8d73282` | D64 | test: Phase 12 UI/UX, a picture of every page and state, each with its pixel checks, in both own themes and two Omarchy-like ones |
| `f54617e` | D67 | test: Phase 12 UI/UX, the chosen tile's fill matches an unchosen one's within one level per channel, as D67 asks |
| `d59c700` | report | docs: Phase 12 UI/UX, the review's report records what was built, how it was checked and the code's contrast figures |
| `acd6630` | D58, D67, D68 | docs: Phase 12 UI/UX, the design records the open list's own rule, a border over its control's fill and the GPU row's intended growth |
| `2a644ac` | D69 | docs: Phase 12 UI/UX, the design draws the focus ring on the focused control alone |
| `12dfc03` | D69 | fix: Phase 12 UI/UX, the focus ring is drawn on the focused control alone |
| `a7688b6` | report | docs: Phase 12 UI/UX, the review's report records D69's build and checks, with the designer's second revision |
| `5e659c9` | D67 revised, D70 | docs: Phase 12 UI/UX, the design frames a chosen tile 3 px and follows the rest of what Omarchy's shell reads |
| `49f044c` | D67 revised | fix: Phase 12 UI/UX, under an Omarchy theme the chosen tile's frame is 3 px and a missing picker key takes Omarchy's own default |
| `da7e14b` | D70 | fix: Phase 12 UI/UX, an Omarchy theme's pressed colour, state widths of 0 and the list's and tooltip's fallbacks follow Omarchy's shell |
| `f2de0bd` | report | docs: Phase 12 UI/UX, the review's report records the code review's two UI changes, D67 revised and D70 |
| `ea0db58` | D71 to D75 | docs: Phase 12 UI/UX, the design takes the owner's answers on a theme's colour forms and fallbacks, and words a refusal by the session |
| `b90b019` | D71, D72 | fix: Phase 12 UI/UX, an Omarchy theme's shell.toml is read as Omarchy's shell reads it, with every colour form and reference it takes |
| `1786c3f` | D73 | fix: Phase 12 UI/UX, an Omarchy theme's missing [controls] keys fall back as Omarchy's shell does, with [style] read as [controls] |
| `3b59f56` | D75 | fix: Phase 12 UI/UX, a refusal's words follow logind's view of the session, so the session at the PC hears that the service refused it |
| `40eaead` | report | docs: Phase 12 UI/UX, the review's report records how D71 to D75 were built and checked |
| `84899f3` | D76 to D80 | docs: Phase 12 UI/UX, the design takes the owner's answers on Omarchy's alphas and the user's own shell.toml |
| `2cb8d28` | D76, D77 | fix: Phase 12 UI/UX, an Omarchy theme's alphas follow Omarchy's shell, a fill's replacing the colour's own and a quoted or out-of-range one read and clamped |
| `8616992` | D79 | fix: Phase 12 UI/UX, an Omarchy theme's files are read without blocking, a plain UTF-8 file of 1 MiB at most, each refusal named |
| `d84b063` | D78 | fix: Phase 12 UI/UX, under an Omarchy theme the user's own shell.toml is merged over the theme's and followed live, as Omarchy's shell does |
| this report's commit | report | docs: Phase 12 UI/UX, the review's report records how D76 to D79 were built and checked |

**Sub-phase 9 (2026-12-07):** the last five rows, in section 7's order: the designer's text of 2026-12-07 first (the design and this report's sections), D71 and D72 together, D73, D75, then this report's results. D74 has no commit of its own: it changes no code. The Sub-phase 8 row above it now gives its hash, `f2de0bd`, which a commit can't give for itself. Nothing is pushed.

**Sub-phase 9 (2026-12-15):** the five rows after `40eaead`, in section 7's 2026-12-15 order: the designer's text of 2026-12-15 first (the design, the spec's two Theme lines and this report's sections), D76 with D77, D79, D78 with AGENTS.md's, the README's, the project overview's and the PRD's lines, then this report's results. D80 has no commit of its own: it changes no code. The 2026-12-07 row above them now gives its hash, `40eaead`, which a commit can't give for itself. Nothing is pushed.

## 12. Official documentation and technical references

All read on 2026-11-26 unless marked.

- WCAG 2.2, Understanding 1.4.11 Non-text Contrast: <https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html> (inactive components exempt; state indicators need 3:1 against adjacent colours; hover treatments not required; no boundary required for a button its text identifies; focus indicator against the adjacent background).
- WCAG 2.2, Understanding 4.1.3 Status Messages: <https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html> (a status message gives "the success or results of an action").
- WCAG2ICT for WCAG 2.2: <https://www.w3.org/TR/wcag2ict-22/> (4.1.3 "applies directly as written"; Note 1: software not using markup still needs status messages exposed, "typically enabled through the use of accessibility services of the user agent or other platform software").
- WCAG 2.2, Understanding 2.5.3 Label in Name: <https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html> (symbolic text is not a visible label; the name should start with the label as a best practice). The unit toggles' names "Celsius" and "Fahrenheit" for "°C" and "°F" stand.
- WCAG 2.2, Understanding 2.3.1 Three Flashes or Below Threshold: <https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html> (a flash is a pair of opposing changes of 10 % or more; the area limit is 25 % of a 10° field, a 341 × 256 px rectangle at 1024 × 768).
- WCAG 2.2, Understanding 2.4.11 Focus Not Obscured (Minimum): <https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html> (partial obscuring is allowed; the 1.5 s and 5 s notice at the panel's foot never hides a focused control entirely).
- WCAG 2's relative luminance and contrast ratio: the formula as the design's tests implement it (<https://www.w3.org/TR/WCAG22/#dfn-relative-luminance>, not re-read today).
- GTK 4, `gtk_accessible_announce` (since 4.14): <https://docs.gtk.org/gtk4/method.Accessible.announce.html>.
- GTK 4, GtkScale, CSS nodes (`marks`, `mark`, `indicator`, `label`, `trough`, `highlight`, `slider`): <https://docs.gtk.org/gtk4/class.Scale.html>.
- GTK 4, `GtkCssProvider:prefers-color-scheme` (since 4.20; the docs say it is for media queries and don't say it changes the built-in theme): <https://docs.gtk.org/gtk4/property.CssProvider.prefers-color-scheme.html>.
- GTK's Default theme source, `gtk/theme/Default/_common.scss`, main branch: <https://github.com/GNOME/gtk/blob/main/gtk/theme/Default/_common.scss> (read through its raw file; GNOME's GitLab answered 406): scale marks `gtkalpha(currentColor, 0.55)`; `%scale_highlight` border and background in `$selected_bg_color`, transparent when disabled; `focus-ring("> trough", $offset: 10px)`; tooltips `transparentize(black, 0.2)` with white text; the overlay scrollbar slider `gtkalpha($fg_color, 0.4)`; dropdown rows in `$menu_selected_color`; `%linked_not_left` and `%linked_not_right`.
- Omarchy's stock themes' `colors.toml` (23 of 24 folders) and its `shell.toml` template, Omarchy's own package files, read 2026-11-26 and named here by theme only (on 2026-12-15, 24 of 24 folders: below).
- **Read 2026-12-01:** GTK 4, CSS Overview: <https://docs.gtk.org/gtk4/css-overview.html> (`E:backdrop` corresponds to `GTK_STATE_FLAG_BACKDROP`; nothing on state propagation or on what `:root` matches); GTK 4, `GtkStateFlags`: <https://docs.gtk.org/gtk4/flags.StateFlags.html> (`GTK_STATE_FLAG_BACKDROP`: "Widget is in a background toplevel window"); GTK 4, CSS Properties: <https://docs.gtk.org/gtk4/css-properties.html> ("Starting with 4.16, GTK supports custom properties"; `:root` and `var()` since 4.16; inheritance not stated); libadwaita, CSS Variables: <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/css-variables.html> (variables re-declared on `:root` or on one widget; inheritance not stated).
- **Read 2026-12-01, Omarchy's own package files, by name:** `default/themed/shell.toml.tpl` (`[controls]`, `[popups]`, `[tooltip]`, `[menu]`, `[image-picker]`, `[hyprland]`), `omarchy-theme-set-templates` (`shell_gradient`), `default/hypr/helpers.lua` (`transparent_window`, `0.985 0.96`), `default/hypr/toggles/window-glassy.lua`, `default/hypr/workspace-modes.lua` (`1.0 override` on a floating workspace), the stock themes' `hyprland.lua` files (only kanagawa sets an opacity, for terminals) and the `colors.toml` keys of the 23 themes (every key the app reads, and `selection`, in all 23; no own `shell.toml`; the same in all 24 on 2026-12-15, anduril-bluechip included).
- **Read 2026-12-01, for D67 and D68:** Omarchy's `[image-picker]` in its `shell.toml` template ("Carousel-style picker shown directly over the desktop, with no card surface or backdrop wash"; `selected-border` the accent at 1.0, `unselected-border` the foreground at 0.28; no width, no fill); GTK's source on its main branch, `gtk/ui/gtkdropdown.ui`: <https://github.com/GNOME/gtk/blob/main/gtk/ui/gtkdropdown.ui> (no child of the dropdown's button has a `valign`, so none is baseline-aligned) and `gtk/theme/Default/_common.scss` (a button's `min-height: 24px`, `min-width: 16px`, `padding: 4px 9px`; a text button's sides 16 px; nothing for `dropdown > button`); GTK 4, `GtkSizeGroup`: <https://docs.gtk.org/gtk4/class.SizeGroup.html> ("Generally, size groups don't interact well with widgets that trade height for width"; "GtkSizeGroup objects are referenced by each widget in the size group"); GTK 4, `GtkLabel:yalign`: <https://docs.gtk.org/gtk4/property.Label.yalign.html> ("The vertical alignment of the label text inside its size allocation", default 0.5). Whether GTK 4.24, the version installed, has the same template and rules is **unverified**; D68's geometry checks prove the result.
- **Read 2026-12-02, for D69:** GTK 4.24.1's source on GNOME's GitHub mirror: `gtk/gtkwindow.c`, <https://github.com/GNOME/gtk/blob/4.24.1/gtk/gtkwindow.c> (`gtk_window_set_focus_visible` sets `GTK_STATE_FLAG_FOCUS_VISIBLE` on the focus widget and each ancestor; `synthesize_focus_change_events` gives `GTK_STATE_FLAG_FOCUSED` to the new focus widget alone, its ancestors `FOCUS_WITHIN` and, when focus is visible, `FOCUS_VISIBLE`); `gtk/gtkwidget.c`, <https://github.com/GNOME/gtk/blob/4.24.1/gtk/gtkwidget.c> (`GTK_STATE_FLAGS_DO_SET_PROPAGATE` is `INSENSITIVE | BACKDROP`); `gtk/theme/Default/_drawing.scss`, <https://github.com/GNOME/gtk/blob/4.24.1/gtk/theme/Default/_drawing.scss> (the `focus-ring` mixin, `$focus-state: 'focus:focus-visible'`, its ring set on `&:#{$focus-state}`). docs.gtk.org, CSS Overview, <https://docs.gtk.org/gtk4/css-overview.html> (`E:focus-visible`: "Set on focus widget and all ancestors, unlike CSS"; `E:focus-within`: "Set on all ancestors of the focus widget, unlike CSS"; `:focus` is `GTK_STATE_FLAGS_FOCUSED`). MDN, `:focus-visible`, <https://developer.mozilla.org/en-US/docs/Web/CSS/:focus-visible> ("applies while an element matches the `:focus` pseudo-class and the UA determines via heuristics that the focus should be made evident on the element"); W3C Selectors Level 4's summary table, <https://www.w3.org/TR/selectors-4/> (`:focus-visible`: "an E element that has user input focus …"; its section 9.4 wasn't reached).
- **Read 2026-12-02, for D67's revision and D70** (Sub-phase 8's CRV-05 and CRV-04): the code review's report, `docs/prp/deep-review/code-review.md` (CRV-04, CRV-05, section 6, Appendix A), not edited; Omarchy's packaged shell, by name: `shell/plugins/image-picker/ImagePicker.qml` (lines 834–835, `strokeWidth: item.selected ? 3 : 1`), `shell/Commons/Color.qml` (`composed`, `flatColor`, and the `popups`, `tooltip` and `imagePicker` defaults), `shell/Commons/Style.qml` (the state colour and width chains, the alpha defaults, "Set a state's border width to 0 to drop that border"), `shell/Commons/Border.qml` (`surfaceWidths`, `surfaceSpec`, `controlSpec`, `controlWidths`), `shell/Ui/Dropdown.qml` (line 30) and `shell/Ui/Button.qml` (line 83); GTK 4.24.1's `gtk/theme/Default/_common.scss`, <https://github.com/GNOME/gtk/blob/4.24.1/gtk/theme/Default/_common.scss> (`flowbox > flowboxchild { padding: 3px; }`). The code review's reading of GTK 4.24.1's `gtktooltip.c` and `gtktooltipwindow.c` (the tooltip window parented with `gtk_widget_set_parent`) and of `ensure_state_flag_backdrop` is cited from its report, not re-read.
- **Read 2026-12-07, for D71 to D75** (Sub-phase 9; Omarchy's package by name, read-only): `shell/Commons/Color.qml` (`parseShell`, `pick`, `pickAlpha`, `firstColorToken`, `flatColor`, `composed`, the `popups`, `tooltip` and `imagePicker` defaults, `mergeShell`, `loadColors`), `shell/Commons/BorderGeometry.js` (`clamp`, `clampAlpha`, `padHex`, `qmlHexColor`, `canonicalColor`, `parseWidthSpec`), `shell/Commons/Style.qml` (`styleString`, `styleAlpha`, the colour tokens, widths and alphas, `colorFromHex`, `resolveStateColor`, the state colours, `focusStateColor`, `applyShellValues` with `[style]` "the legacy name for [controls]"), `shell/Commons/Border.qml` (`resolveValueRef`, `alpha`, `cssColor`, `localOrSurfaceSpec`, `surfaceSpec`, `controlColor`, `controlAlpha`, `controlSpec`), `shell/Commons/Util.qml` (`alpha`, `clampAlpha`), `default/themed/shell.toml.tpl` (every line within the line reader's grammar), the `omarchy-theme-set-templates` script (`render_templates`, "Don't overwrite configs the theme already ships"; `apply_shell_section_overrides`), the `omarchy-display-text-size` script (the user's `shell.toml`, `[font]` only), and the stock themes' folders (no `shell.toml`; tokyo-night's `shell.lock.toml`, `[lock]`). OpenDeepCool's own code, read the same day: `crates/odc-app/src/theme.rs`, `model.rs`, `client.rs`, `startup.rs`, `boot.rs`, `ui/mod.rs`, `ui/window.rs`; `crates/odc-service/src/dbus.rs` (`sender`, `Shared::check`, `Shared::refused`, `Shared::refusal`, `add_watch`) and `polkit.rs` (`failed`); `docs/spec/dbus.md` (lines 23, 24 and the error table); the AT-SPI scenarios `not_available`, `refused` and `boot_remote`; the code review's CRV-04 and Q-CRV-1; Phase 10's decisions log, D32 and D39; Phase 10's solution review, P10-05.
- **Read 2026-12-15, for D76 to D80** (Sub-phase 9's second follow-up; Omarchy's package by name, read-only, the four alpha readers re-read on 2026-12-16): `shell/Commons/Color.qml` (`home`, `pick`, `pickAlpha`, `firstColorToken`, `flatColor`, `composed`, the `popups`, `tooltip`, `notifications`, `menu`, `polkit`, `lock` and `imagePicker` colours, `loadColors`, `themeShellValues`, `userShellValues`, `parseShell`, `mergeShell`, `loadShell`, `loadUserShell`, `colorsFile`, `shellFile`, `userShellFile`), `shell/Commons/Util.qml` (`clamp`, `clampAlpha`, `alpha`), `shell/Commons/Style.qml` (`styleRawNum`, `styleNum`, `styleAlpha`, `styleString`, the alpha defaults, `colorFromHex`, `resolveStateColor`, the state colours, `normalFillFor` to `focusFillFor`, the `*BorderFor` functions), `shell/Commons/Border.qml` (`value`, `resolveValueRef`, `alpha`, `cssColor`, `resolvedGradient`, `borderValue`, `localOrSurfaceSpec`, `surfaceSpec`, `controlColor`, `controlAlpha`, `controlSpec`), `shell/Commons/BorderGeometry.js` (`canonicalColor`), `shell/Ui/` (the seven `surfaceSpec` callers), `shell/shell.qml` (`applyTheme`), `shell/plugins/image-picker/ImagePicker.qml` (lines 63–64 and 1012–1013), `shell/plugins/panels/clock/Panel.qml`; `default/themed/shell.toml.tpl` (236 lines); the `omarchy-theme-set-templates` and `omarchy-display-text-size` scripts (the second again on 2026-12-16: it writes `$HOME/.config/omarchy/shell.toml` in place, never by a move, and makes the folder when it is missing); the 24 stock themes' folders. Omarchy's repository, branch `quattro`: the themes folder, <https://github.com/omacom/omarchy/tree/quattro/themes>, and `themes/anduril-bluechip/colors.toml`, read 2026-12-16. Quickshell, `FileView`: <https://quickshell.org/docs/types/Quickshell.Io/FileView/> (read 2026-12-15). ECMA-262, StringToNumber (§7.1.4.1): <https://tc39.es/ecma262/multipage/abstract-operations.html>, and MDN, `Number`: <https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Number> (read 2026-12-15). fifo(7): <https://man7.org/linux/man-pages/man7/fifo.7.html>, and open(2): <https://man7.org/linux/man-pages/man2/open.2.html> (read 2026-12-16). OpenDeepCool's own code, read the same days: `crates/odc-app/src/theme.rs` and `theme/tests.rs`, `ui/omarchy.rs`, `ui/window/follow.rs`, `ui/window.rs` (`keep`), `window_style.rs`, `flags.rs`, `main.rs`, `tests/theme.rs`, `tests/common/mod.rs`; `crates/odc-service/src/settings.rs` (its file bound); `README.md`, `AGENTS.md` and `docs/prp/solution-reviews/project-overview.review.md` (the lines to update). Phase 12's plan, D15; the tracking file's Q15; Phase 10's decisions log, D39; Phase 10's solution review, P10-05.
- Earlier sources the design cites and this review relies on unchanged (not re-read today): WCAG 2.2 Understanding 2.5.8 (the switches' and knobs' spacing exception), 1.4.3 (the inactive-component exception), 2.2.2; GNOME HIG, keyboard and back button; libadwaita's disabled opacity.

## Appendix A: coverage

How each cell was checked: **S** a screenshot (file name), **C** the code, **K** a computed contrast (Appendix B), **T** an existing test, **N** a new screenshot test (section 7, D64). "✗" marks a defect, with its decision.

### A1. OpenDeepCool's own themes, every page and state

| Page or state | Dusk (dark) | Snowday (light) |
|---|---|---|
| How the theme is chosen; no desktop preference | C `theme_choice.rs` (no preference gives Dusk), T 48 cases | C (a light preference gives Snowday), T |
| Header: title, gear (rest, pressed, insensitive, hidden), close | C `window.rs:196–219`, T `window.rs` header tests; K icon 11.0, pressed gear 4.0, insensitive gear 3.5 (exempt); no picture: N S-7 | C, T; K 8.6, 4.0, 2.5 (exempt); N S-7 |
| Display page, tiles at rest, chosen tile | S `display-page.png` (first paint); K caption 11.0, chosen caption 7.0, tile border 4.2, chosen border 6.3 | S `light-display.png`; K caption on card 11.0, chosen frame 5.0 outside and 6.4 on the card, edge 1.27 (D53) |
| Display, unavailable and lost reading | S `display-page.png` (flags, reasons; numbers are the first paint's, UIX-14); K reason line 6.9 | no picture: N S-1; K reason 5.0 |
| Display, Music tiles live and still; reduced motion | C `display_page.rs`, `follow.rs`, T `live_tiles`; motion has no picture (mockups show a moment) | the same |
| Configuration, Theme and Display cards | S `configuration-page.png` (state c: warning, switch insensitive; GPU row); K warning 5.6, hint 5.3 | S `light-configuration.png` (state c; no GPU row): N S-2; K 6.4, 6.5 |
| Theme card, system theme followed (section disabled) | S `disabled-dark.png`; K disabled 2.8 (exempt), frame 2.8 | S `disabled-light.png`; K 3.1, 3.1 |
| Theme card, own theme chosen (b) | C, T `theme_choice.rs`; no picture (S-10 shows it) | the same |
| Linked toggles | S: inner corners rounded ✗ D59 | S `light-configuration.png`: ✗ D59 |
| GPU row: one GPU, several, open list | S `configuration-startup.png` (one GPU: no row), `configuration-page.png` (several); open list: N S-8 | several: N S-2; list: N S-8 |
| Music card: switch, scales | S `configuration-page.png`: marks 3.9 ✗, bar GTK blue ✗ (D57) | S `light-configuration.png`: marks 3.1 = disabled ✗, bar blue ✗ (D57) |
| Startup card on the page: on, off, not fully on, starting, unknown, flip running, failures | C `startup.rs`, `boot.rs`, T `window.rs` boot tests; K warning note 5.6, info note 5.3, disabled switch exempt; no picture of the card: N S-3 | the same; K 6.4, 6.5; N S-3 |
| Off screen ("is off", "isn't running") | S `off-screen.png` ("is off"); "isn't running": N S-4 | N S-4 |
| Not available in this session | C, T; K text 6.5 on the ground: N S-5; the session at the PC refused, its own words (D75, 2026-12-07): N S-16 | K 5.1: N S-5 |
| Cooler banners (not connected, no access, sending fails) | C `banners.rs`, T; K text on tints 8.2–8.8, icons 3.6–5.2; not announced ✗ D60; N S-6 | K 6.9–7.1, icons 3.5–4.1; N S-6 |
| Refreshed and refusal notice | C, T; K 8.9 on `--surface`; "Refreshed" not announced ✗ D60; long text ✗ D62 | K 11.0 |
| Tooltips, list rows, scrollbars | C: GTK's built-in colours ✗ D58 | ✗ D58 |
| Focus ring | C `app.css:169` (219 after this sub-phase's rules); K 6.3 on the ground, 5.1 on a card; scale's second ring ✗ D57; no picture: N S-9, whose pictures then showed a ring on every box around the focused control ✗ D69 | K 5.0, 6.4; N S-9; ✗ D69 |
| Disabled look | S `disabled-dark.png`, C (D55) | S `disabled-light.png` |
| Theme switch leaves nothing old | C `follow.rs:192–220` (provider reloaded, classes, preview and tiles redrawn); GTK's own parts ✗ D58; N S-10 | the same |
| Window sizes, scrolling, not resizable | C `size.rs`, T `size.rs` (natural, capped, 640 × 480, not available small) | the same |
| Window opacity: Opaque, Transparent, Glassy | C `window_style.rs`, T the window-style test; the own Transparent 0.985 in both window states (D65: no change) | the same |
| Long text | C: max-width-chars on every wrapping label but three ✗ D62; N S-12, S-13 | the same |
| Keyboard order and focus moves | C, T `window.rs` (page change focus), design Keyboard; AT-SPI can't type keys (decisions log D71) | the same |
| Target sizes | C: icon buttons 32 × 32; switches 32 × 18 and knobs 16 px (WCAG 2.5.8 spacing exception, design); toggles, dropdown and tiles over 24 px tall (S) | the same |

### A2. Omarchy's stock themes

Every page draws from the same tokens, so for each theme the pages' contrast is the theme's row in Appendix B, checked **K** from its `colors.toml` and the template `shell.toml`, through the app's mapping (**C** `theme.rs:237–312`). No screenshot can show a stock theme (the tests may not read Omarchy's files: rules 12 and 14), so **N** S-8, S-10, S-11 and S-14 draw two made-up Omarchy-like themes, and D65's local check runs the 23 real files once (24 at its next run, 2026-12-15: osaka-jade gone, anduril-bluechip new). Under the owner's rule (D65) each theme's own contrast is what the app shows: the table lists, as facts, where a theme's own values are under WCAG's minimum, and none of it is changed. What changes for every theme is D57 (the marks become its `muted`, so they join the hints below), D58 (a tooltip and the open list take its `[tooltip]` and `[popups]`, GTK's other parts its tokens), D66 (Transparent's 0.96 while inactive) and D67 (a chosen tile framed in its `[image-picker]` colours, a chosen toggle filled without a border).

| Theme | Pages where the theme's own values are under WCAG's minimum (as built) |
|---|---|
| catppuccin, ethereal, everforest, gruvbox, hackerman, kanagawa, lumon, retro-82, ristretto, solitude, starship, tokyo-night, vantablack, jade-horse, anduril-bluechip (new on 2026-12-15) | Hints, notes and reason lines on every page (Display reasons, the GPU and Theme lines, the off screen's and not-available's text, the dropdown notes), the hollow status dots, the scale marks (as built all but hackerman, starship and vantablack; after D57 all, as hints); everforest and gruvbox a chosen toggle's label at 4.35 and 4.38 (UIX-16) |
| catppuccin-latte, flexoki-light, last-horizon, lupine, matte-black | The above, and the warning text (the lost-reading line under the preview, Start at boot's warning notes) |
| miasma | The above, and the pressed gear's icon (2.57) |
| nord | Hints and marks, and the pressed gear's icon (2.89) |
| rose-pine | Hints, marks, warning text, and the accent on the card (focus ring, chosen border, on switch: 2.86) and on the pressed gear (2.41) |
| white | Hints and marks, and the accent on the card (2.80) |
| osaka-jade | No `colors.toml`: the app used its own theme by the desktop's preference (C `ui/omarchy.rs`). **Gone from Omarchy on 2026-12-15**; no stock theme takes that path now, and a made-up test covers it (D80, R2) |

### A3. Layout checks

| Check | How | Result |
|---|---|---|
| Spacing rhythm (2, 4, 6, 8, 10, 14, 18, 24; 26 and 36 in the column; 64 and 68 at the foot) | C `page.rs`, `config_page.rs`, `display_page.rs`, `window.rs`, `app.css`, against the design | As designed; the design said 8 px between status items, the code has 4 (D63 text) |
| Type scale (1.73, 1.44, 1.2, 1, 0.83 em; weights 400 and 600) | C `app.css`, T `type_scale.rs`, S | As designed; marks' colour ✗ D57 |
| Alignment: one column of controls; centred page titles; centred status rows (D25) | S `configuration-page.png` (controls start at one x), `display-page.png`, `off-screen.png` | As designed; titles above the text of button groups and the dropdown ✗ D68 (the owner's answer to Q-UIX-2) |
| Sizes and targets | C, S | As designed (A1) |
| Window at its minimum, capped and resized | C `size.rs`, T | Not resizable by design (D16); scrolls when capped |
| Long text | C each label's `max-width-chars` and ellipsis | ✗ D62 (three labels) |
| Live tiles and reduced motion | C `display_page.rs`, `follow.rs`, T | As designed; 2.2.2 by D5; 2.3.1 estimated below threshold |
| Keyboard order and focus | C, T, design; S-9's and S-11's pictures | As designed; the ring on the focused control alone ✗ D69 |
| Dialogs | C | The app has none; the password dialog is the desktop's own |

## Appendix B: contrast in every theme

WCAG 2 ratios computed by hand, as built at `646d889`; the owner's rule of 2026-12-01 changes none of them, and D65's local check pins them from the code. On 2026-12-02 that check computed every figure from the code: 38 differed from the hand figures by one step in their last digit, and the table now gives the code's (section 9); no mark ✗ changed. **Sub-phase 9 (2026-12-15):** on 2026-12-16 the check computed every stock row again, anduril-bluechip's for the first time: each figure is the table's at its precision, so none changed; pair 12 is the unlit dot blended unrounded, one step from the preview's rounded dot in five themes (section 9). The pairs: **1** `--fg` on `--bg` (the ground); **2** `--fg` on `--surface` (a card); **3** and **4** `--muted` on the ground and the card; **5** and **6** `--yellow` on the ground and the card (warning text); **7** and **8** `--accent` on the ground and the card (focus ring, chosen border, on switch); **9** `--accent` on the selected fill over the ground (the pressed gear); **10** a chosen tile's caption (`--fg` on the selected fill over the ground; on the card in Snowday, D53); **11** a chosen toggle's label (`--fg` on the selected fill over the card); **12** a lit against an unlit dot on the preview; **13** a control's border on the ground and on the card (the design's own 3:1 bar, not a WCAG need, UIX-17); **14** `--disabled` on the card (exempt, for D55's order); **15** the scale marks as GTK draws them (55 %; after D57 the marks are pair 4). Needs: text 4.5 (1–6, 10, 11, 15), non-text 3.0 (7–9, 12). ✗ marks a figure under its need. Omarchy's controls use the template's alphas (border 0.40, selected 0.18); the own themes their palettes'.

| Theme | Mode | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Dusk** | dark | 11.0 | 8.9 | 6.5 | 5.3 | 6.9 | 5.6 | 6.3 | 5.1 | 4.0 | 6.9 | 5.8 | 6.5 | 4.2 / 3.7 | 2.8 | 3.9 ✗ |
| **Snowday** | light | 8.6 | 11.0 | 5.1 | 6.5 | 5.0 | 6.4 | 5.0 | 6.4 | 4.0 | 11.0 | 8.6 | 8.9 | 3.4 / 3.7 | 3.1 | 3.1 ✗ |
| catppuccin | dark | 11.3 | 8.7 | 2.5 ✗ | 1.9 ✗ | 12.9 | 9.9 | 7.8 | 6.0 | 4.9 | 7.1 | 5.5 | 6.4 | 3.0 / 2.7 | 2.7 | 3.8 ✗ |
| catppuccin-latte | light | 7.1 | 6.0 | 1.9 ✗ | 1.6 ✗ | 2.3 ✗ | 2.0 ✗ | 4.3 | 3.7 | 3.3 | 5.4 | 4.7 | 5.1 | 1.9 / 1.8 | 2.4 | 2.4 ✗ |
| ethereal | dark | 13.7 | 11.9 | 4.9 | 4.25 ✗ | 10.9 | 9.5 | 5.6 | 4.9 | 3.8 | 9.2 | 7.6 | 9.0 | 3.0 / 2.96 | 2.95 | 4.4 ✗ |
| everforest | dark | 7.4 | 6.4 | 1.6 ✗ | 1.35 ✗ | 6.8 | 5.9 | 5.7 | 5.0 | 3.8 | 4.9 | 4.35 ✗ | 5.0 | 2.5 / 2.3 | 2.3 | 3.1 ✗ |
| flexoki-light | light | 18.6 | 15.0 | 2.0 ✗ | 1.6 ✗ | 2.3 ✗ | 1.9 ✗ | 6.4 | 5.1 | 4.3 | 12.6 | 10.2 | 11.7 | 2.6 / 2.5 | 3.95 | 3.95 ✗ |
| gruvbox | dark | 8.2 | 6.4 | 2.3 ✗ | 1.8 ✗ | 6.7 | 5.3 | 5.9 | 4.7 | 4.0 | 5.4 | 4.38 ✗ | 5.0 | 2.5 / 2.3 | 2.3 | 3.1 ✗ |
| hackerman | dark | 17.5 | 15.8 | 1.6 ✗ | 1.4 ✗ | 14.5 | 13.1 | 15.0 | 13.6 | 9.3 | 10.8 | 9.3 | 11.3 | 3.5 / 3.5 | 3.5 | 5.5 |
| kanagawa | dark | 11.3 | 8.9 | 2.2 ✗ | 1.8 ✗ | 6.8 | 5.4 | 11.3 | 8.9 | 7.1 | 7.1 | 5.7 | 6.6 | 3.0 / 2.7 | 2.7 | 3.8 ✗ |
| last-horizon | dark | 19.1 | 19.1 | 2.45 ✗ | 2.45 ✗ | 3.25 ✗ | 3.25 ✗ | 7.3 | 7.3 | 4.4 | 11.6 | 11.6 | 14.3 | 3.7 / 3.7 | 3.7 | 6.1 |
| lumon | dark | 12.1 | 10.7 | 1.7 ✗ | 1.5 ✗ | 5.9 | 5.2 | 8.8 | 7.8 | 5.4 | 7.4 | 6.5 | 7.8 | 3.1 / 3.0 | 3.0 | 4.33 ✗ |
| lupine | light | 15.4 | 14.8 | 2.6 ✗ | 2.5 ✗ | 4.65 | 4.45 ✗ | 4.8 | 4.6 | 3.4 | 10.8 | 10.3 | 11.7 | 2.4 / 2.4 | 3.6 | 3.6 ✗ |
| matte-black | dark | 10.1 | 9.0 | 1.5 ✗ | 1.3 ✗ | 2.9 ✗ | 2.6 ✗ | 7.4 | 6.5 | 5.1 | 7.0 | 6.0 | 7.0 | 2.6 / 2.6 | 2.6 | 3.7 ✗ |
| miasma | dark | 8.8 | 7.7 | 2.8 ✗ | 2.4 ✗ | 3.9 ✗ | 3.45 ✗ | 3.9 | 3.4 | 2.57 ✗ | 5.9 | 5.2 | 5.9 | 2.6 / 2.5 | 2.5 | 3.43 ✗ |
| nord | dark | 9.2 | 7.4 | 1.7 ✗ | 1.4 ✗ | 8.0 | 6.4 | 4.6 | 3.7 | 2.89 ✗ | 5.8 | 4.8 | 5.6 | 2.8 / 2.6 | 2.5 | 3.5 ✗ |
| retro-82 | dark | 13.4 | 11.7 | 2.95 ✗ | 2.6 ✗ | 6.3 | 5.4 | 9.3 | 8.1 | 5.9 | 8.5 | 7.3 | 8.7 | 3.1 / 3.0 | 3.0 | 4.45 ✗ |
| ristretto | dark | 10.9 | 9.3 | 2.8 ✗ | 2.4 ✗ | 9.9 | 8.5 | 6.3 | 5.4 | 3.9 | 6.8 | 5.8 | 6.8 | 3.0 / 2.8 | 2.8 | 4.0 ✗ |
| rose-pine | light | 6.7 | 6.1 | 1.5 ✗ | 1.35 ✗ | 2.05 ✗ | 1.9 ✗ | 3.1 | 2.86 ✗ | 2.41 ✗ | 5.1 | 4.7 | 5.1 | 1.9 / 1.8 | 2.4 | 2.4 ✗ |
| solitude | dark | 11.6 | 11.6 | 2.2 ✗ | 2.2 ✗ | 13.4 | 13.4 | 4.7 | 4.7 | 3.1 | 7.7 | 7.7 | 9.1 | 2.8 / 2.8 | 2.8 | 4.24 ✗ |
| starship | dark | 15.6 | 12.8 | 5.2 | 4.27 ✗ | 10.7 | 8.8 | 8.3 | 6.8 | 4.8 | 9.1 | 7.4 | 8.9 | 3.6 / 3.36 | 3.35 | 5.0 |
| tokyo-night | dark | 8.1 | 6.9 | 1.9 ✗ | 1.6 ✗ | 8.5 | 7.3 | 6.8 | 5.8 | 4.7 | 5.7 | 4.8 | 5.4 | 2.4 / 2.3 | 2.3 | 3.1 ✗ |
| vantablack | dark | 21.0 | 17.4 | 4.9 | 4.05 ✗ | 13.3 | 11.1 | 6.3 | 5.2 | 4.1 | 13.6 | 9.9 | 12.2 | 3.7 / 3.8 | 3.8 | 6.0 |
| white | light | 21.0 | 11.5 | 3.95 ✗ | 2.2 ✗ | 8.9 | 4.9 | 5.1 | 2.80 ✗ | 3.3 | 13.8 | 7.8 | 8.9 | 2.85 / 2.6 | 4.0 | 4.0 ✗ |
| jade-horse | dark | 13.1 | 10.0 | 4.0 ✗ | 3.1 ✗ | 9.4 | 7.2 | 8.5 | 6.5 | 5.1 | 7.8 | 6.1 | 7.2 | 3.3 / 2.96 | 2.95 | 4.2 ✗ |
| anduril-bluechip (new on 2026-12-15) | dark | 13.3 | 11.5 | 2.4 ✗ | 2.1 ✗ | 7.8 | 6.8 | 5.1 | 4.5 | 3.5 | 9.0 | 7.3 | 8.7 | 2.9 / 2.95 | 2.96 | 4.4 ✗ |
| osaka-jade (gone on 2026-12-15) | — | no `colors.toml`: the app's own theme was used | | | | | | | | | | | | | | |

**anduril-bluechip** (added 2026-12-15): computed by hand by the designer, and by the code on 2026-12-16 (below), from its `colors.toml` (`background` `#0a0b0c`, `lighter_background` `#1a1c1e`, `foreground` `#d6d4cd`, `muted` `#4d4f52`, `accent` `#3d7bff`, `yellow` `#ba9f80`, `mode` dark; the same installed and in Omarchy's repository, branch `quattro`) with the template's alphas (border 0.40, selected 0.18) and the code's method: WCAG 2's relative luminance with the 0.03928 threshold, the selected fill and the border blended over the ground or the card unrounded (`over()`), and `--disabled` the foreground at 40 per cent over the card, rounded per channel (`#656664`), as `Tokens::disabled()` gives it. Each figure was worked twice. Luminances: ground 0.00330, card 0.01144, foreground 0.6579, `muted` 0.0778, accent 0.2238, `yellow` 0.3679, `--disabled` 0.1319. Pair 12 compares a lit dot (the foreground) with an unlit one (the foreground at 0.12 over the card, 0.0317). D65's local check computes the row from the code at the build (section 7's D80); a figure that differs replaces this one, as on 2026-12-02. **Sub-phase 9 (2026-12-15):** it ran on 2026-12-16, and every figure is the code's at the table's precision (13.28, 11.52, 2.40, 2.08, 7.84, 6.80, 5.14, 4.46, 3.49, 9.02, 7.34, 8.67, 2.91 / 2.95, 2.96, 4.39), so none is replaced (section 9). Its hints, its marks as built and its control borders are under their bars, as in most themes; its warning text, accent, pressed gear and chosen toggle's label meet theirs.

**D55's order** (disabled weaker than a hint, pair 14 under pair 4): holds in both own themes and in 4 of the 23 stock themes (ethereal, starship, vantablack, jade-horse), and is reversed in the other 19 by the theme's own `muted` (on 2026-12-15, 4 of 24 and the other 20: anduril-bluechip's pair 14, 2.96, is above its pair 4, 2.1). Under the owner's rule nothing changes (D65): the disabled look keeps its other signals, its text stays weaker than the live text in every theme (pair 14 under pair 2), and the three code comments that claimed the order for every theme are corrected.

## Appendix C: design text corrected (D63)

In `docs/design/settings-app.md`, by the designer, on 2026-11-26: the meaning of "decisions log Dnn" (above the decisions table); D36's status items (4 px apart, 8 px between a dot and its words); Size and scrolling (the widest page is the Music group's rows of five, about as wide as Load's six; the feedback label's overlay around `pages`; no terminal commands; three more labels in the text-width table); the Display page bar (title centred, D30) and its width; the scale knobs' "Found and not changed" (the cause is the stock border, D57); the switches' placement and Start at boot's row (`valign` start, D28; no "Turning on…" lines, D27); the off screen's width and its session without a card (no terminal commands); the states table and the coverage check (no commands under a failed or unknown switch); `--selection` (nothing selects text since D48), `--radius` and the type table (no command box); the contrast table's row 15; the Tab order (no banner button) and the switches' keyboard line (no Copy button); the token count (31); the flash estimate; the scales' marks, bar and ring (D57); GTK's own parts (D58); the linked toggles (D59); the announcements (D60); the names table (D61); the screenshot list (D64).

On 2026-12-01, after the owner's rule: D56's row, its answers and every passage that relied on it (the token bullet, the coverage row, the screenshot list, Task 63's "Found and not changed", the Theme card's note on the disabled order) now say it was withdrawn before it was built; D57, D58 and D64 revised, D65 and D66 added, with the answers of 2026-12-01; the token table (the tooltip, popup-card and backdrop tokens; `--surface`'s and `--muted`'s rows; a missing `selection`'s alpha), the opacity tables (Transparent's inactive 0.96; the open list and tooltips under an Omarchy theme) and "How it's applied" (the owner's rule). Two citations of "decisions log D56" in the tiles' paragraph and in "An unavailable tile" were not slips: they cite Phase 10's decisions file, whose D56 is "How a tile's dots are coloured". They now cite D55 first and name Phase 10's file in full, so nobody reads them as this table's withdrawn D56.

Later on 2026-12-01, after the owner's answers (plan D13): D67 and D68 added, and D28's row, D65's (the rule's scope) and D66's (the chosen border no longer unfollowed) amended; the 2026-11-26 answers (all four questions answered) and the 2026-12-01 answers (the check table, the owner's answers, the unverified points, the sources); the Display page's tiles (the chosen tile and the tiles at rest under an Omarchy theme), the Rows section (D68's paragraph and its table of offsets), the token table (`--ctl-selected-border`, `--pick-selected`, `--pick-unselected`; 45 tokens), the window classes (`omarchy`), "How it's applied" (the scope), the screenshot list and the coverage table.

On 2026-12-02, after the build and its tests: D69 added (the focus ring on the focused control alone), with the passages that describe the ring (D57's row, Task 61's tile table, the icon buttons' states, the Tokens "Focus ring" bullet, the palette, the Keyboard section, the screenshot list's S-9 and S-11 rows, a coverage row); D58's row (the list view's own rule, as built); D67's row (a border with an alpha shows over the control's own fill, as the checks expect); D68's row and the Rows paragraph (the 11 px growth, intended).

Later on 2026-12-02, for Sub-phase 8's findings: D67's row revised (the 3 px frame, `--pick-ring`, the picker's own fallbacks), D70 added, D58's row (the list's and the tooltip's widths and missing borders), the token table (`--pick-ring`, `--tip-border-width`, the pressed fill, the hover and focus borders at width 0; 47 tokens), the Display page's chosen tile, the 2026-12-01 check table's two rows, the screenshot list (S-15), and a new "Answers decided on 2026-12-02, the code review's UI findings" with Q-UIX-5; in the mockups' style sheet, the sample Omarchy theme's chosen tile's inset ring, 2 px.

On 2026-12-07, for Sub-phase 9 (the owner's answers of 2026-12-04, plan D14): D71 to D75 added; D70's row (the pressed fallback and D32's, answered); a new "Answers decided on 2026-12-07, the colour forms, the fallbacks and a refusal's words" (the sources, the forms, the line reader, Omarchy's readers by key, what isn't followed, D73's lines, Q-UIX-6 and D75's words); the 2026-12-01 check table's row on a missing key; the 2026-12-02 answers (the pressed fallback, Q-UIX-5 answered); the screenshot list (S-15's third picture, `not-available-local-dusk`, the remote words of `not-available-{dusk,snowday}`); the Fallback rules; the token table's `[controls]`, `[tooltip]` and `[popups]` rows; the open values (unquoted width lists, the fallbacks, a colour's own alpha); Gradients; Refused changes; Not available in this session (when, text, announcements, an administrator's rule); the States table; the accessible names table; and "How the app learns it's in a remote or inactive session". No mockup and no mockup source changed.
