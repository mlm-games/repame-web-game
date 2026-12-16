# repame-web-game

The shared shell for repame web-portal games (Poki, CrazyGames, Y8 et al.
behind one API), extracted from the games built on
`repame-web-game-template`. Targets repose 0.39 / repame 0.3.50.

## Modules

- `platform` — the ad-break state machine the sim queues requests into
  (`Platform`, `PlatformRequest`), free of SDK types so the sim stays
  headless. `platform::host` runs them through the Playgama bridge (ads,
  cloud save, foreground lifecycle) or an offline stand-in with the same
  break timings. Games implement `platform::host::CloudSave` for their save
  resource; offline-only games use the default `NoSave` host.
- `ui::palette` — chunky widget styling (stroked buttons, outlined labels,
  anchored rects/discs) parameterised by a per-game `Theme`. Icon buttons
  delegate to `repose-material`'s `FilledIconButton`.
- `ui::touch` — the floating virtual joystick: pointer-owned stick with a
  following ring, feeding the same analog vector as the keyboard.
- `audio` — synth SFX over `repame-audio`. Games describe cues via the
  `AudioCue` trait (name, spec, cooldown); the director installs variation
  sets and rides the master mute (ads/background).

The app shell itself (frame loop, shared UI state, screens) differs per
game and stays in the games.

## Features

- `playgama` (default) — the Playgama bridge host. Without it the host is
  offline-only.
- `ui` (default) — `repose-core`/`repose-ui`/`repose-material` widgets.
- `audio` (default) — the synth SFX director.
