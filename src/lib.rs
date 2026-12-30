#![forbid(unsafe_code)]

//! Identity by Contract: who is claimed, `identify`, and what an identity may do by it,
//! `authorize`, each a feature of this one technology (ADR-0050, amendment
//! 2026-12-30).

#[cfg(feature = "authorize")]
pub mod authorize;
#[cfg(feature = "identify")]
pub mod identify;
