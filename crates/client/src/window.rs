//! **The window's own code, a file a window** (item 5579,
//! `docs/STRUCTURE.md` §1): [`App`]'s methods, moved out of `main.rs`
//! unchanged, so that two items on two windows edit two files. `main.rs`
//! keeps the arguments, `App`'s fields, the event loop and `main`; a child
//! of the crate's root sees those fields as they are, private.

use super::*;

pub(crate) mod bar;
pub(crate) mod deliver;
pub(crate) mod game;
pub(crate) mod keys;
pub(crate) mod map;
pub(crate) mod modal;
pub(crate) mod mouse;
pub(crate) mod orders;
pub(crate) mod page;
pub(crate) mod ping;
pub(crate) mod present;
pub(crate) mod scene;
pub(crate) mod strip;
