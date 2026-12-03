//! milk — simplified flow maps.
//!
//! Pipeline: [`problem::build`] → [`filter`] → [`skeleton`] → [`route`] →
//! [`spec::build`] → [`svg`] (or [`tikz`], or [`geojson`]). Each step is a pure function. In the lines
//! mode (flows with categories), [`lanes`] orders the lines of each
//! corridor; [`pipeline::run`] assembles it all.

pub mod aggregate;
pub mod filter;
pub mod flowmodel;
pub mod geojson;
pub mod html;
pub mod lanes;
pub mod model;
pub mod pipeline;
pub mod problem;
pub mod route;
pub mod schematize;
pub mod skeleton;
pub mod spec;
pub mod svg;
pub mod tikz;

pub use model::*;
