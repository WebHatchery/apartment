# Second Story

Second Story is a cozy building-management game about caring for a neglected
apartment block and the people who live there. Keep the building financially
stable and livable through a 36-month career. Repair rooms and shared spaces,
review applicants, respond to tenant requests, and weigh rent against what
residents can afford.

## Play

- Tap a room or the lobby to inspect it and see what you can do next.
- Use **People** for residents and applications, and **Inbox** for messages and tasks.
- Use **End Month** (or Space) to advance the simulation and review the monthly report.
- Open **Menu** (or Esc) for settings and save controls.

Run from the project directory in the RustGames workspace:

```powershell
..\rust_management\cargo.ps1 run -p apartment
```

## Editions and saves

The `demo` Cargo feature ends the game after three monthly turns, roughly
90 in-world days. The demo and full game use separate save and settings
namespaces. New saves use a versioned envelope; the loader accepts older
unwrapped saves and rejects newer unsupported formats without overwriting them.

The itch publisher uses `itch.json`. Its HTML5 path requires a prepared WebGL
package in `dist/webgl/` and substitutes a demo build; the Windows channel is
not changed by that substitution. `-SkipDemoBuild` reuses an existing demo
module, so use it only after checking that the module is the intended build.
Do not run a publisher for local checks.

## Project documentation

- [Development guide](docs/DEVELOPMENT.md): current interface, cutaway and
  tenant art, code map, local checks, and capture workflow.
- [Concept art](docs/concept_art/second_story/README.md): visual reference boards,
  not an implementation plan.
- [TODO.md](TODO.md): current work queue.
