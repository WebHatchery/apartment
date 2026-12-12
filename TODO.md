# Second Story TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Exercise building-catalogue recovery.** The New Game screen now retains load
  diagnostics and offers Retry and Back. Exercise both controls against an actual malformed
  catalogue, confirm a corrected catalogue can be retried, and confirm saved progress remains
  untouched. The failure layout has been captured at normal, minimum landscape, and portrait sizes.

- [ ] **P1 — Exercise neighbourhood-catalogue recovery.** Verify malformed or incomplete
  `assets/neighborhoods.json` opens the New Game error with Retry and Back, then confirm a corrected
  catalogue starts a campaign without affecting existing saves.

- [ ] **P2 — Finish migrating retained source-local tests.** The full game is already exposed
  through `src/lib.rs`; move remaining `src/**/tests.rs` and test-only helpers into `tests/` without
  recreating the completed library extraction. Retain only coverage justified by the current testing
  policy.

## Desktop resolution

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `menu` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Building** (`src/ui/building_view.rs`, `src/ui/header.rs`, `src/ui/workspace_nav.rs`, `src/ui/workspace_tasks/narrow.rs`).
  The resource tiles and two navigation bands squeeze the cutaway. Keep cash,
  date, urgent requests and Next Month in one rail. Defer portfolio totals to
  Finances and remove inactive tab plates. Check top floor selection in portrait
  and wide layouts.

- [ ] **Applications and room care** (`src/ui/application_panel.rs`, `src/ui/apartment_panel.rs`, `src/ui/tenant_panel.rs`, `src/ui/hallway_panel.rs`).
  Repeated Accept and Reject pairs compete with rooms. Show rent and fit per plain
  row, with one selected applicant, terms and action pair beside the vacancy.
  Replace room summary boxes with the repair price and condition when relevant.
  Test last applicant, occupied unit and unaffordable hallway work.

### P2

- [ ] **Property selection and city** (`src/state/menu/building_select.rs`, `src/ui/city_view.rs`, `src/ui/ownership_panel.rs`, `src/ui/city_view/market.rs`).
  Let the facade or district lead. Replace equal framed property briefs with name
  and price, opening ownership terms and prerequisites on selection above
  purchase. Check locked buildings and filtered empty results.

- [ ] **People, letters, tasks and finances** (`src/ui/tenants_view.rs`, `src/ui/workspace_inbox.rs`, `src/ui/workspace_tasks.rs`, `src/ui/workspace_finances.rs`).
  Drop duplicate workspace headings and row borders. Keep unresolved names,
  deadlines and net cash aligned. Open one letter, tenant or policy breakdown at a
  time. Check unread queues, past months and return position.

- [ ] **Events, coaching and summaries** (`src/ui/event_modal.rs`, `src/ui/month_summary.rs`, `src/ui/career_summary.rs`, `src/state/gameplay_coach.rs`).
  Dismiss coaching before decisions. Lose nested report boxes, defer line items
  and keep consequences, monthly net or final outcome beside Continue or replay.
  Test long choices, insolvency and demo end.

### P3

- [ ] **Menu** (`src/state/menu.rs`).
  Keep the sunset and one clear start or resume stack. Remove extra backing around
  utilities and defer save metadata until load. Check no save and recovery.
