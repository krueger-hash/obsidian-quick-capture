//! Quick Capture core: everything that is not UI.
//!
//! Vocabulary follows `GLOSSARY.md` at the repo root (Capture, Target, Target Mode,
//! Matching Note, Match Rule, Path Pattern, Property Rule, Line Prefix, Template, Vault).
//!
//! Time is always passed in as a local `NaiveDateTime` (`now`) so everything is testable.

pub mod error;
pub mod obsidian;
pub mod resolve;
pub mod settings;
pub mod template;
pub mod write;

mod frontmatter;
mod paths;

pub use error::CoreError;
pub use resolve::{Destination, resolve};
pub use settings::{
    ConditionOp, MatchRule, PropertyCondition, Settings, Target, TargetMode, ValidationIssue,
    ValidationSeverity,
};
pub use write::{SendOutcome, send};
