#![cfg_attr(windows, feature(windows_by_handle))]
#![forbid(unsafe_code, rust_2018_idioms)]

mod aggregate;
#[cfg(feature = "arrow-report")]
pub mod arrow_report;
mod common;
mod crossdev;
pub mod inodefilter;

pub mod traverse;

pub use aggregate::aggregate;
pub use common::*;
pub(crate) use inodefilter::InodeFilter;
