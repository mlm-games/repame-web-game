//! The shell every repame web-portal game shares, extracted from the games
//! built on `repame-web-game-template`:
//!
//! - [`platform`] — the ad-break state machine the sim queues requests into,
//!   with a host that runs them through the Playgama bridge (or an offline
//!   stand-in with the same timings) and syncs the save to the portal cloud.
//! - [`ui`] — chunky widget styling ([`ui::palette`]) and the floating
//!   virtual joystick ([`ui::touch`]), parameterised by a per-game theme.
//! - [`audio`] — synth SFX playback: games describe cues, the director
//!   installs variations and rides the master mute.
//!
//! The app shell itself (frame loop, shared UI state, screens) differs per
//! game and stays in the games; this crate is the parts that were identical.

pub mod platform;

#[cfg(feature = "audio")]
pub mod audio;

#[cfg(feature = "ui")]
pub mod ui;
