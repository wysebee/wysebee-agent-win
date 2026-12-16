//! Wysebee Agent for Windows, bar the window.
//!
//! A small app in the notification area that pairs with Wysebee Cloud and runs the "Run local
//! program" tools one agent's settings hold, and the scripts its skills declare, after the
//! person allowed each on this PC — and the folder tools, over the folders the person
//! picked here.
//! It runs no model. The agent-link protocol is the contract.
//!
//! - [`programs`]: reading a program, filling its blanks, finding and running it.
//! - [`skills`]: reading a skill's `SKILL.md` and file list, and putting a skill in place.
//! - [`folders`]: the person's local folders, and the four folder tools over them.
//! - [`approvals`]: the state file and what the person allowed.
//! - [`secrets`]: the link's secret, in the Credential Manager.
//! - [`cloud`]: which Wysebee Cloud, and the rule its address must pass.
//! - [`link`]: the protocol's HTTP calls.
//! - [`signin`]: signing in to Wysebee in the person's browser, so pairing needs no code.
//! - [`agent`]: the [`Agent`] the shell drives: pairing, the poll loop, the calls.
//!
//! Nothing here knows of Tauri. **Every folder, the secret store, the cloud address and
//! the `PATH` searched are handed in** ([`agent::Options`]), so the tests use temporary
//! folders, a secret store in memory and a fake cloud on 127.0.0.1.

pub mod agent;
pub mod android;
pub mod approvals;
pub mod cloud;
pub mod folders;
pub mod guard;
pub mod link;
pub mod programs;
pub mod screen;
pub mod secrets;
pub mod signin;
pub mod skills;
pub mod toolkit;

#[cfg(test)]
pub(crate) mod links;

pub use agent::{Agent, OpenUrl, Options, Status, Step, Timing};

/// The app's version: the workspace `Cargo.toml`'s.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
