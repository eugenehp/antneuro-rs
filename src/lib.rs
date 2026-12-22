//! # antneuro
//!
//! A Rust driver for **ANT Neuro eego** amplifiers (eego mylab / eego sports:
//! EE-211 … EE-225, EE-410, EE-411, EE-430, EE-511; board ids 24–36, 51).
//! It drives ANT Neuro's eego SDK, loaded at runtime ([`eego`]);
//! the SDK exists for Windows and Linux.
//!
//! The API is the [`core::Board`] trait:
//! `prepare_session`, `start_stream`, `get_board_data` /
//! `get_current_board_data`, `insert_marker`, `stop_stream`,
//! `release_session`. Data comes back as one `Vec<f64>` per row of the board
//! descriptor ([`descr`]).
//!
//! ```no_run
//! use antneuro::prelude::*;
//!
//! # fn main() -> antneuro::Result<()> {
//! let mut board = AntNeuro::new(AntNeuroBoard::Ee411, InputParams::default());
//! board.prepare_session()?;
//! board.start_stream(DEFAULT_BUFFER_SIZE, "")?;
//! std::thread::sleep(std::time::Duration::from_secs(1));
//! let data = board.get_board_data(None, Preset::Default)?;
//! board.release_session()?;
//! # Ok(())
//! # }
//! ```

pub mod board;
pub mod core;
pub mod descr;
pub mod eego;
#[cfg(feature = "lsl")]
mod lsl;

pub use crate::core::{Error, Result};

/// The `rlsl` the LSL outlets are built on (feature `rlsl-013`). Use it from
/// here rather than depending on `rlsl` yourself, so both stay one version.
#[cfg(feature = "rlsl-013")]
pub use rlsl;

pub mod prelude {
    pub use crate::board::{AntNeuro, AntNeuroBoard};
    pub use crate::core::{Board, InputParams, DEFAULT_BUFFER_SIZE};
    pub use crate::descr::{BoardDescr, Preset};
}
