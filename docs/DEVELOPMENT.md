# Developing Second Story

Second Story is about caring for a building and the people who live in it. Keep the cutaway as the main interface: show what changed where it happened, then let a contextual panel explain the exact cost, condition, or action. A repair should be visible in the room, not just in a ledger.

## Current interface and art

| Screen | What the player should be able to do |
| --- | --- |
| Building | See occupancy, wear, and improvements in the cutaway. Tap a unit or the lobby for its actions; use the building's Details for building-wide choices. Tall towers scroll without moving the fixed navigation. Closing a panel returns the space to the building. |
| People | Compare residents and their unit, happiness, and rent. Open applications or follow a request without searching through unrelated panels. |
| Finances | See available cash, recurring costs, and the price of a policy change before choosing it. Keep history and detailed reports secondary. |
| City and market | Compare locations and listings, then review price, financing, and occupancy before committing to a purchase. |
| Inbox and Tasks | Read one message or resolve one request at a time, with a visible route back to the list. |
| Tutorial and turn end | Uncle Artie's coach points at the relevant control. End Month opens a summary based on the closed monthly ledger; dismiss the report to return to the building or see the final outcome. |

- The units and lobby share one cutaway perspective. Room design controls the wall and furniture palette; wear, repair, lighting, soundproofing, kitchen upgrades, and resident belongings are rendered from state. An upgraded kitchen replaces the counter in place. Do not reintroduce permanent damage into the base artwork.
- Tenants share a ground line with measured sole and neck anchors for each pose. Sitting and cooking require suitable furniture or a kitchen. All views use the same portrait identity and expression. Keep head/body atlas pairs matched; review the four resident sets across poses and moods after changing art.
- Use warm interiors against cooler seasonal exteriors. Improve readability through silhouettes, props, and light before adding overlays. Explain important state in text as well as colour. Keep art and input bound to the same visible room geometry.
- Ambient poses and keepsakes are presentation, not a simulated daily schedule. Reduced motion holds ambient animation still. Fixtures convey the condition of their space; selecting them opens the room or lobby actions, not a separate fixture-management screen.
- The normal desktop canvas is 1280 × 720; also review wide 1920 × 1080, short 960 × 540, minimum landscape 640 × 480, and portrait 390 × 844 as relevant. Measure the canvas, not the window frame. The generated web host uses a 16:9 embedded canvas and adapts to fullscreen. Keep essential actions accessible by touch.

[Concept art](concept_art/second_story/README.md) is inspiration, not a list of shipped mechanics. [TODO.md](../TODO.md) is the sole active task list.

## Code map

| Area | Start here |
| --- | --- |
| Entry and shared menu | [main.rs](../src/main.rs) owns the window and frame loop; [lib.rs](../src/lib.rs) exposes game modules. |
| Layout and navigation | [screen_layout.rs](../src/screen_layout.rs), [header.rs](../src/ui/header.rs), [workspace_nav.rs](../src/ui/workspace_nav.rs), and [gameplay_views.rs](../src/state/gameplay_views.rs). |
| Tower and residents | [building_view.rs](../src/ui/building_view.rs) coordinates [geometry](../src/ui/building_view/geometry.rs), [room art](../src/ui/building_view/scene_art.rs), [wear](../src/ui/building_view/condition_art.rs), [upgrade layers](../src/ui/building_view/room_story.rs), [resident dressing](../src/ui/building_view/resident_dressing.rs), and the [seasonal backdrop](../src/ui/building_view/backdrop.rs). Read [resident_sprite.rs](../src/ui/resident_sprite.rs) for pose and portrait alignment. |
| Actions and monthly close | [gameplay_actions.rs](../src/state/gameplay_actions.rs) dispatches intents; [gameplay_turn.rs](../src/state/gameplay_turn.rs) runs the turn and closes the ledger; [gameplay_month.rs](../src/state/gameplay_month.rs) and [month_summary.rs](../src/ui/month_summary.rs) handle the report. |
| Content, saves and editions | [assets/](../assets/) contains data and textures; [data/](../src/data/) loads catalogues, [save/](../src/save/) handles persistence, and [release_mode.rs](../src/release_mode.rs) controls the demo and save namespaces. |

## Run and check locally

From the project directory in the RustGames workspace:

```powershell
..\rust_management\cargo.ps1 run -p apartment
..\rust_management\cargo.ps1 check -p apartment --target wasm32-unknown-unknown
..\rust_management\cargo.ps1 run -p apartment --features demo
..\rust_management\cargo.ps1 test -p apartment balance_report '--' --ignored --nocapture
```

The ignored balance test runs the 36-month simulation with six strategies over
many seeds and writes the untracked `balance_report.md`. Run it for economy
tuning, not for a docs-only change. Follow [AGENTS.md](../AGENTS.md) and
[CODE_STANDARDS.md](../CODE_STANDARDS.md#83-validation) for change-specific
checks. A Cargo build or check does not publish a release.

## Capture and review

Use [the game's capture wrapper](../scripts/capture_ui.ps1) for the affected
states. The harness seeds representative gameplay without advancing the player's
save. Scene suffixes name the PNG; window arguments control the requested size.

```powershell
.\scripts\capture_ui.ps1 -Scenes unit_open_showcase -Frames 16 -WindowWidth 1280 -WindowHeight 720
.\scripts\verify_ui_captures.ps1
```

Use [capture.rs](../src/game/capture.rs) and [capture_seeds.rs](../src/game/capture_seeds.rs)
for the complete scene mapping. For UI changes, review affected interactions as
well as captures. The verifier checks required files, compact dimensions and
duplicate images; it does not certify that older captures depict the latest art.
Replace the equivalent capture only when rechecking that scene.

Current examples from the cutaway refresh: [Full HD building](verification/ui_showcase_wide.png),
[portrait building](verification/ui_building_portrait.png),
[selected unit](verification/ui_unit_open_showcase.png),
[People roster](verification/ui_tenants_showcase.png), and
[resident fit matrix](verification/ui_resident_sprites.png).

### Resident fit test

The gallery uses the gameplay renderer for all 60 supported combinations:
four characters, three body poses, and five facial expressions. The
[atlas frames](../src/ui/resident_sprite/atlas.rs) pair a point below each jaw
with a point inside each collar, in source-image pixels. The torso draws over
the head so the front of the shirt covers the base of the neck. Review chin
clearance across the row and compare each face with the resident's hands.

On a 1920 × 1080 display, capture the gallery at native fullscreen size:

~~~powershell
& ..\macroquad-toolkit\scripts\capture_ui.ps1 -GameDir . -Prefix APARTMENT -Scenes resident_sprites -Frames 12 -Fullscreen
~~~
