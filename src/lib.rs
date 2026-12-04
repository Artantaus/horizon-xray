//! Engine-independent policy core for Horizon X-Ray.
//!
//! This crate deliberately contains no Horizon SDK or private renderer types yet.
//! The Horizon integration must be pinned to the exact game + mixins commits before
//! a loadable .hmod can be produced.

mod config;
mod render_policy;

pub use config::{
    OreSelection, XrayConfig, DEFAULT_OPACITY_PERCENT, MAX_OPACITY_PERCENT,
    MIN_OPACITY_PERCENT,
};
pub use render_policy::{BlockRenderInfo, RenderDecision, decide_rendering};
