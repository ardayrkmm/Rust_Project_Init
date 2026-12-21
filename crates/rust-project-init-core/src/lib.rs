//! Core generator logic for rust-project-init
//!
//! This crate provides the template discovery, validation, and generation
//! functionality for creating new Rust projects.

pub mod error;
pub mod generator;
pub mod template;
pub mod validator;

pub use error::{Error, Result};
pub use generator::Generator;
pub use template::{Template, TemplateId};
