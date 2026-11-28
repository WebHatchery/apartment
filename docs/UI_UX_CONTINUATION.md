# Second Story UI/UX continuation guide

## Scope

`docs/UI_UX_OVERHAUL_BRIEF.md` records the original direction: make the building the main interface while preserving the campaign and its warm, imperfect pixel-art style. This guide maps the current implementation and its remaining presentation work. Follow `AGENTS.md` and the current user instructions for validation and screen sizes.

## Implemented

- The Building workspace gives the cutaway the full available area until a selection opens a contextual panel. Apartments and the lobby are selectable in the world; building Details leads to applications, shared spaces, ownership and finances. Inbox also leads to tasks and requests.
- Context panels share layout bounds and a Close control. The world viewport clips drawing and input together, with Up/Down controls for taller buildings. Tutorial coaching follows the current selection and building actions.
- Room and hallway condition is shown through wear in the cutaway, with exact values and repair actions in contextual panels. Existing base room textures still contain baked-in wear and furniture.
- Residents have stable identity-based dressing and ambient animation in `src/ui/building_view/resident_dressing.rs` and `src/ui/resident_sprite.rs`. Reduced motion holds the animated details still.
- Ending a month opens a summary built from the actual monthly report. Input is guarded while it is open; the final-month capture exercises the summary before the campaign outcome. Seasonal backdrop palettes and details follow the campaign month.

## Code map

- `src/lib.rs` exposes the game modules; the binary owns the window and frame loop.
- `src/screen_layout.rs`, `src/ui/common.rs`, `src/ui/header.rs` and `src/ui/workspace_nav.rs` define the shell and shared layout.
- `src/ui/building_view.rs` and its submodules draw the building, resident dressing and seasonal backdrop. Context panels live in `src/ui/`, including `apartment_panel.rs`, `hallway_panel.rs`, `application_panel.rs` and `ownership_panel.rs`.
- `src/state/gameplay_views.rs` and `gameplay_actions.rs` route selection, overlays and actions. `gameplay_turn.rs` and `gameplay_month.rs` prepare the monthly report and summary; `src/ui/month_summary.rs` renders it.
- `src/game/capture.rs` maps deterministic capture scenes to screens and state. `src/game/capture_seeds.rs` supplies showcase data.

## Remaining presentation work

- Consider a panel transition only if its drawing and input bounds move together. The former tween was removed because those bounds disagreed.
- Base room textures retain baked-in wear and furniture; replace or revise those assets if further condition-dependent art requires it.
- Consolidate legacy layout configuration deliberately when presentation tuning needs it. The responsive geometry does not use the old header, panel split, unit width/height and floor height fields; unit gap is still read.

The actionable queue, including any interaction investigations, lives in `TODO.md`. Do not treat this guide as a separate backlog.

## Capture and validation

Use the shared capture wrapper and current validation guidance in `AGENTS.md` and `CODE_STANDARDS.md`; publishing requires user authorization. Capture only affected scenes and states, at the resolution requested for the current task. Captures are rendering evidence and do not replace interaction checks.

Useful scene keys include `building_details`, `unit`, `unit_scrolled`, `hallway`, `hallway_scrolled`, `ownership`, `applications`, `condition_worn`, `condition_repaired`, `resident_sprites`, `month_summary`, `month_final`, `season_spring`, `season_summer`, `season_autumn` and `season_winter`. The wrapper sets window dimensions; scene suffixes name captures rather than setting their size. See `src/game/capture.rs` for the complete mapping and deterministic state adjustments.
