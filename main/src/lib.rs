//! # edge-domain-valueobject
//!
//! The `ValueObject` port contract and `NonEmptyString` reference implementation.
//!
//! A value object has no identity — equality is by field value.

#![deny(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod api;

pub use api::NonEmptyString;
pub use api::ValidationRequest;
pub use api::ValueObjectError;

// Promoted from saf:: -- these are api/-declared port traits/types this crate
// exposed only via saf:: upstream; api:: is this repo's only surface, so they
// move here unchanged (same symbol, same declaration site in api/).
pub use api::ValueObject;
