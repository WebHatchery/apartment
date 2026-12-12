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
