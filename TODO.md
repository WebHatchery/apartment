# Second Story TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Exercise building-catalogue recovery.** The New Game screen now retains load
  diagnostics and offers Retry and Back. Exercise both controls against an actual malformed
  catalogue, confirm a corrected catalogue can be retried, and confirm saved progress remains
  untouched. The failure layout has been captured at normal, minimum landscape, and portrait sizes.

- [ ] **P1 — Stop silently replacing invalid neighbourhood data.**
  `src/city/neighborhood.rs::load_neighborhood_config` returns an empty map on any load/parse error.
  Propagate a source-labelled diagnostic and validate required neighbourhood entries before creating
  a campaign.

- [ ] **P2 — Finish migrating retained source-local tests.** The full game is already exposed
  through `src/lib.rs`; move remaining `src/**/tests.rs` and test-only helpers into `tests/` without
  recreating the completed library extraction. Retain only coverage justified by the current testing
  policy.

- [ ] **P2 — Reconcile the UI continuation guide with implemented work.** Update
  `docs/UI_UX_CONTINUATION.md` against the current library, month-summary and seasonal capture paths
  in `src/game/capture.rs`. Remove completed roadmap entries and obsolete
  target-directory/publishing instructions; name only genuinely remaining presentation work.

- [ ] **P2 — Check selected-room visibility in compact panels.** Use the existing
  apartment/hallway/ownership capture scenes and agent-driven pointer input at 390x844 and 640x480.
  Reproduce whether selecting a scrolled room hides it behind the bottom panel; if so, adjust
  selection-aware scroll positioning without moving hit targets away from the artwork.
