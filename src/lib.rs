#![warn(missing_docs)]
//! bitcoin-rpc-conversions - Bitcoin RPC Type Conversions
//!
//! This crate provides type conversion utilities for mapping Bitcoin Core
//! JSON-RPC types to appropriate Rust types.
//!
//! ## Features
//!
//! - Categorizes Bitcoin Core JSON-RPCs into Rust types
//! - Maps Bitcoin-specific types to rust-bitcoin primitives (`bitcoin::Txid`, `bitcoin::BlockHash`, `bitcoin::Amount`, `bitcoin::Address`)
//!
//! ## Usage
//!
//! Add this to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! bitcoin-rpc-conversions = "0.1.0"
//! ```
//!
//! ## Example
//!
//! ```rust
//! use bitcoin_rpc_conversions::{BitcoinRpcType, TypeRegistry};
//!
//! let category = TypeRegistry::categorize("string", "txid");
//! assert_eq!(category, BitcoinRpcType::BitcoinTxid);
//! assert_eq!(category.to_rust_type(), "bitcoin::Txid");
//! ```
//!
//! ## License
//!
//! MIT or Apache-2.0

pub mod conversions;

pub use bitcoin_rpc_types::{BtcMethod, HashOrHeight};
pub use conversions::{BitcoinRpcType, TypeRegistry};
