---
target: this interface
total_score: 24
max_score: 40
na_heuristics: 
p0_count: 0
p1_count: 2
target_identity: "file:/home/gabriel/personal/estante/rust/ui/list.slint"
target_fingerprint: "sha256:11df1dea37fba778160176087d80f5eccf1db8cfbdf070fa87cf0dafbd34954b"
target_path: /home/gabriel/personal/estante/rust/ui/list.slint
timestamp: 2026-11-27T20-28-43Z
slug: rust-ui-list-slint
---
## Design Health Score

| # | Heuristic | Score | Key issue |
|---|---|---:|---|
| 1 | Visibility of System Status | 3/4 | Save/status feedback exists; feedback for every library action is unclear from source. |
| 2 | Match System / Real World | 3/4 | Game-oriented labels and artwork fit; “Back” can clear search. |
| 3 | User Control and Freedom | 3/4 | Keyboard, pointer, controller, search, and categories are supported. |
| 4 | Consistency and Standards | 2/4 | Documented Enter behavior conflicts with Return launching the selected game. |
| 5 | Error Prevention | 2/4 | A Return key press can launch a game without clear confirmation. |
| 6 | Recognition Rather Than Recall | 3/4 | Toolbar actions are labeled, but shortcut behavior is not consistently discoverable. |
| 7 | Flexibility and Efficiency | 3/4 | Multiple input methods and navigation paths are represented. |
| 8 | Aesthetic and Minimalist Design | 2/4 | The library source combines selected-game details, recent game, status, and many toolbar actions. |
| 9 | Error Recovery | 2/4 | Launch and no-results recovery states need runtime verification. |
| 10 | Help and Documentation | 1/4 | No visible shortcut guidance is evident in the primary screen source. |
| **Total** |  | **24/40 — Acceptable** | Significant improvements needed. |

These scores are source-based. The live rendering, visual hierarchy, and runtime accessibility were not verified.

## Design Specificity Verdict

**LLM assessment:** The surface is recognizably a game library: artwork, title and activity details, launcher information, search, categories, recent games, and controller-aware controls all fit Estante. It still relies on familiar game-artwork and bottom-toolbar patterns; the main opportunity is making the selected game the clear focus while reducing the always-present action set.

**Deterministic scan:** The exact scan returned `[]` with exit 0, but `.slint` is outside the detector’s documented file extensions. Treat this as no applicable detector result, not as validation that the native UI is clean. A prior broad scan was out of scope and is discarded. No browser overlay is available for this native desktop target.

**Visual evidence:** No current screenshot fixture or live capture was available. The saved previews are explicitly proposals, not the current implementation, so they were not used as visual truth.

## Overall Impression

Estante’s source gives the game selection useful context and supports multiple input methods. The biggest opportunity is to make the primary path—browse, understand, launch—more predictable by reducing competing toolbar choices and aligning keyboard behavior with the documented interaction.

## What’s Working

- Selection can connect artwork with title, activity, description, genres, and optional launcher/path details ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:1945)).
- The game list and toolbar controls include accessible labels and focus handling ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:303)).
- Recent-game access is labeled with the game title and exposes an accessible action ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:2056)).

## Priority Issues

1. **[P1] Reduce the main toolbar’s decision load.** The library toolbar contains roughly ten actions—Play, Edit, Back, Settings, alphabet navigation, Search, Category, Add, Tray, and Quit. On compact screens, scrolling can hide actions instead of clarifying their priority. Keep the frequent library actions visible and group management and exit actions in a labeled menu.
   **Suggested command:** `$impeccable distill rust/ui/list.slint`

2. **[P1] Align Enter/Return with the documented interaction.** The interface spec says Space plays and Enter opens details, while the current key handler plays the selected game on Return ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:1881)). This risks launching a game when the user expects details. Make the handler and visible shortcut hints agree.
   **Suggested command:** `$impeccable harden rust/ui/list.slint`

3. **[P2] Make “Back” match what it does.** In the library, this control clears the search query when one exists; otherwise it requests library focus ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:2121)). “Back” implies navigation. Use a context-specific “Clear search” label or make it consistently navigate back.
   **Suggested command:** `$impeccable clarify rust/ui/list.slint`

4. **[P2] Verify assistive-technology focus bounds.** The source represents list items with 1×1 rectangles while rendering the artwork separately ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:181)). Confirm that screen-reader users can focus, identify, and select each game; connect accessible bounds to the visible item if needed.
   **Suggested command:** `$impeccable audit rust/ui/list.slint`

## Persona Red Flags

- **Alex, power user:** Many toolbar actions compete for attention, and Return-to-play conflicts with the documented shortcut map.
- **Jordan, first-timer:** “Back” may clear search instead of returning, and the primary screen source does not show shortcut guidance.
- **Sam, screen-reader user:** The 1×1 list-item rectangles may make focus movement difficult; confirm in the native accessibility tree.

## Minor Observations

- Recent-game titles can be elided in a fixed-width widget ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:2056)).
- The details pane scrolls vertically with scrollbars hidden; check that overflow is discoverable ([list.slint](/home/gabriel/personal/estante/rust/ui/list.slint:1986)).

## Questions to Consider

- Which actions must stay on the library screen, and which can move into a menu?
- Should Enter open details and Space launch, as the interface spec describes?
- Can the library keep search and category access fast while making one selected game feel like the focus?
