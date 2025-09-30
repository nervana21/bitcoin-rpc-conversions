//! Core types for Bitcoin RPC conversions
//!
//! This module provides the core types and utilities for converting
//! Bitcoin RPC types to Rust types, including categorization and mapping.

use bitcoin_rpc_types::{BtcArgument, BtcResult};

/// Bitcoin RPC types based on their semantic meaning and usage patterns.
/// This enum provides a systematic way to categorize and map JSON-RPC types to Rust types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitcoinRpcType {
    /// Generic string values
    String,
    /// Boolean true/false values
    Boolean,
    /// Null/empty values
    Null,

    /// Bitcoin transaction hash/transaction ID (32-byte hash in reverse byte order)
    BitcoinTxid,
    /// Bitcoin block hash (32-byte hash in reverse byte order)
    BitcoinBlockHash,
    /// Bitcoin amounts expressed in satoshis (1 BTC = 100,000,000 satoshis)
    BitcoinAmount,
    /// Bitcoin addresses (P2PKH, P2SH, Bech32, Bech32m, etc.)
    BitcoinAddress,

    /// Union type that can be either a block hash or block height
    HashOrHeight,

    // Numeric types with specific domains
    /// Network port numbers (0-65535)
    Port,
    /// Small bounded integers (u32)
    SmallInteger,
    /// Large integers for counts, heights, timestamps (u64)
    LargeInteger,
    /// Floating-point values for rates, probabilities, percentages, difficulties
    Float,

    // Complex types
    /// Arrays of transaction IDs (txids)
    TxidArray,
    /// Arrays of strings (addresses, keys, etc.)
    StringArray,
    /// Generic arrays with dynamic content
    GenericArray,
    /// Specific Bitcoin objects (Transaction, Block, etc.)
    BitcoinObject,
    /// Dynamic JSON objects
    GenericObject,

    /// Optional dummy fields for testing
    Dummy,
    /// Fallback for unrecognized types
    Unknown,
}

impl BitcoinRpcType {
    /// Convert the category to its corresponding Rust type string
    pub fn to_rust_type(&self) -> &'static str {
        match self {
            BitcoinRpcType::String => "String",
            BitcoinRpcType::Boolean => "bool",
            BitcoinRpcType::Null => "()",
            BitcoinRpcType::BitcoinTxid => "bitcoin::Txid",
            BitcoinRpcType::BitcoinBlockHash => "bitcoin::BlockHash",
            BitcoinRpcType::BitcoinAmount => "bitcoin::Amount",
            BitcoinRpcType::BitcoinAddress => "bitcoin::Address",
            BitcoinRpcType::HashOrHeight => "HashOrHeight",
            BitcoinRpcType::Port => "u16",
            BitcoinRpcType::SmallInteger => "u32",
            BitcoinRpcType::LargeInteger => "u64",
            BitcoinRpcType::Float => "f64",
            BitcoinRpcType::TxidArray => "Vec<bitcoin::Txid>",
            BitcoinRpcType::StringArray => "Vec<String>",
            BitcoinRpcType::GenericArray => "Vec<serde_json::Value>",
            BitcoinRpcType::BitcoinObject => "serde_json::Map<String, serde_json::Value>",
            BitcoinRpcType::GenericObject => "serde_json::Value",
            BitcoinRpcType::Dummy => "String",
            BitcoinRpcType::Unknown => "serde_json::Value",
        }
    }

    /// Check if this category should be treated as optional by default
    pub fn is_optional_by_default(&self) -> bool { matches!(self, Self::Dummy) }

    /// Returns the serde attribute for converting Bitcoin RPC float amounts to satoshis
    ///
    /// Bitcoin RPC returns amounts as BTC floats, but we need satoshis for type safety.
    /// This provides the deserialization attribute to handle the conversion automatically.
    pub fn bitcoin_amount_deserializer_attribute(&self) -> Option<&'static str> {
        match self {
            BitcoinRpcType::BitcoinAmount =>
                Some("#[serde(deserialize_with = \"amount_from_btc_float\")]"),
            _ => None,
        }
    }

    /// Get a description of this category for documentation
    pub fn description(&self) -> &'static str {
        match self {
            BitcoinRpcType::String => "Generic string values",
            BitcoinRpcType::Boolean => "Boolean true/false values",
            BitcoinRpcType::Null => "Null/empty values",
            BitcoinRpcType::BitcoinTxid =>
                "Bitcoin transaction hash/transaction ID (32-byte hash in reverse byte order)",
            BitcoinRpcType::BitcoinBlockHash =>
                "Bitcoin block hash (32-byte hash in reverse byte order)",
            BitcoinRpcType::BitcoinAmount =>
                "Bitcoin amounts expressed in satoshis (1 BTC = 100,000,000 satoshis)",
            BitcoinRpcType::BitcoinAddress =>
                "Bitcoin addresses (P2PKH, P2SH, Bech32, Bech32m, etc.)",
            BitcoinRpcType::HashOrHeight =>
                "Union type that can be either a block hash or block height",
            BitcoinRpcType::Port => "Network port numbers (0-65535)",
            BitcoinRpcType::SmallInteger =>
                "Small bounded integers (u32) for version numbers, verbosity levels, etc.",
            BitcoinRpcType::LargeInteger =>
                "Large integers (u64) for block heights, timestamps, counts, sizes",
            BitcoinRpcType::Float =>
                "Floating-point values for fee rates, probabilities, percentages, difficulties",
            BitcoinRpcType::TxidArray => "Arrays of transaction IDs (txids)",
            BitcoinRpcType::StringArray =>
                "Arrays of strings (addresses, keys, wallet names, etc.)",
            BitcoinRpcType::GenericArray => "Generic arrays with dynamic content",
            BitcoinRpcType::BitcoinObject =>
                "Structured Bitcoin objects (transactions, blocks, etc.)",
            BitcoinRpcType::GenericObject => "Dynamic JSON objects with flexible structure",
            BitcoinRpcType::Dummy => "Optional dummy fields for testing",
            BitcoinRpcType::Unknown => "Unknown or unrecognized types",
        }
    }
}

/// A registry of type mappings for JSON RPC types to Rust types.
///
/// Registry for mapping JSON RPC type identifiers to Rust types.
/// Handles optional fields and supports wildcard matching for dynamic types.
pub struct TypeRegistry;

impl TypeRegistry {
    /// Categorize an RPC type based on its JSON schema type and field name
    pub fn categorize(rpc_type: &str, field: &str) -> BitcoinRpcType {
        let field_norm = normalize(field);
        let mut best_match = BitcoinRpcType::Unknown;
        let mut best_pattern_len = 0;

        for rule in CATEGORY_RULES {
            if rule.rpc_type == "*" || rule.rpc_type == rpc_type {
                if let Some(pat) = rule.pattern {
                    let pat_norm = normalize(pat);
                    let is_exact = rule.exact && field_norm == pat_norm;
                    let is_contains = !rule.exact && field_norm.contains(&pat_norm);
                    if is_exact || is_contains {
                        let pattern_len = pat_norm.len();
                        if pattern_len > best_pattern_len {
                            best_pattern_len = pattern_len;
                            best_match = rule.category;
                        }
                    }
                } else if best_match == BitcoinRpcType::Unknown {
                    best_match = rule.category;
                }
            }
        }
        best_match
    }

    /// Categorizes the BtcArgument type
    pub fn categorize_argument(arg: &BtcArgument) -> BitcoinRpcType {
        Self::categorize(&arg.type_, &arg.names[0])
    }

    /// Categorizes the BtcResult type
    pub fn categorize_result(result: &BtcResult) -> BitcoinRpcType {
        // Use description as fallback when key_name is empty
        let name = if result.key_name.is_empty() { &result.description } else { &result.key_name };
        Self::categorize(&result.type_, name)
    }

    /// Core mapper that returns the Rust type and whether the field is optional
    fn map(rpc_type: &str, field: &str) -> (&'static str, bool) {
        let category = Self::categorize(rpc_type, field);
        (category.to_rust_type(), category.is_optional_by_default())
    }

    /// Maps the BtcArgument type to the Rust type and whether the field is optional
    pub fn map_argument_type(arg: &BtcArgument) -> (&'static str, bool) {
        // Always use the first name - no special handling for unnamed fields in arguments
        let field = &arg.names[0];

        // Field-name override: ensure hash_or_height always maps to the union type
        if normalize(field) == normalize("hash_or_height") {
            return ("HashOrHeight", !arg.required);
        }

        // Handle specific union types with proper type safety
        if let Some(type_str) = &arg.type_str {
            // Check for hash_or_height specifically
            if type_str.iter().any(|s| s.contains("hash_or_height")) {
                return ("HashOrHeight", !arg.required);
            }
            // Fallback for other union types that can't be properly typed
            if type_str.iter().any(|s| s.contains("string or numeric")) {
                return ("serde_json::Value", !arg.required);
            }
        }

        let (ty, is_opt) = Self::map(&arg.type_, field);
        (ty, is_opt || !arg.required)
    }

    /// Maps the BtcResult type to the Rust type and whether the field is optional
    pub fn map_result_type(result: &BtcResult) -> (&'static str, bool) {
        // Special case: ALL result fields of "amount" type should be Float
        if result.type_ == "amount" {
            return ("f64", !result.required);
        }

        // Use description as fallback when key_name is empty
        let name = if result.key_name.is_empty() { &result.description } else { &result.key_name };
        let (ty, is_opt) = Self::map(&result.type_, name);
        (ty, is_opt || !result.required)
    }
}

/// Normalizes names by lowercasing and stripping `_`, `-`, and spaces.
fn normalize(name: &str) -> String {
    name.chars().filter(|c| !matches!(c, '_' | '-' | ' ')).flat_map(|c| c.to_lowercase()).collect()
}

/// A mapping rule that categorizes RPC types based on their JSON schema type and field name patterns
struct CategoryRule {
    rpc_type: &'static str,
    pattern: Option<&'static str>,
    category: BitcoinRpcType,
    exact: bool,
}

#[rustfmt::skip]
const CATEGORY_RULES: &[CategoryRule] = &[
    // Primitives (no pattern needed)
    CategoryRule {
        rpc_type: "string",
        pattern: None,
        category: BitcoinRpcType::String,
        exact: false,
    },
    CategoryRule {
        rpc_type: "boolean",
        pattern: None,
        category: BitcoinRpcType::Boolean,
        exact: false,
    },
    CategoryRule {
        rpc_type: "null",
        pattern: None,
        category: BitcoinRpcType::Null,
        exact: false,
    },
    // Bitcoin-specific string types
    CategoryRule {
        rpc_type: "string",
        pattern: Some("txid"),
        category: BitcoinRpcType::BitcoinTxid,
        exact: false,
    },
    CategoryRule {
        rpc_type: "string",
        pattern: Some("blockhash"),
        category: BitcoinRpcType::BitcoinBlockHash,
        exact: false,
    },
    // Hash or height union type
    CategoryRule {
        rpc_type: "string",
        pattern: Some("hash_or_height"),
        category: BitcoinRpcType::HashOrHeight,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("hash_or_height"),
        category: BitcoinRpcType::HashOrHeight,
        exact: false,
    },
    CategoryRule {
        rpc_type: "*",
        pattern: Some("hash_or_height"),
        category: BitcoinRpcType::HashOrHeight,
        exact: true,
    },
    // Bitcoin amounts (monetary values)
    CategoryRule {
        rpc_type: "number",
        pattern: Some("amount"),
        category: BitcoinRpcType::BitcoinAmount,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("balance"),
        category: BitcoinRpcType::BitcoinAmount,
        exact: false,
    },
    // Handle "type": "amount" fields - specific patterns first
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("balance"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("fee_rate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("estimated_feerate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("maxfeerate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("maxburnamount"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("relayfee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("incrementalfee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "amount",
        pattern: Some("incrementalrelayfee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    // Fallback rule for other "type": "amount" fields (like result amounts)
    CategoryRule {
        rpc_type: "amount",
        pattern: None,
        category: BitcoinRpcType::BitcoinAmount,
        exact: false,
    },
    // Fee and rate fields (floating point)
    CategoryRule {
        rpc_type: "number",
        pattern: Some("fee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("rate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("feerate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("maxfeerate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("maxburnamount"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("relayfee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("incrementalfee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("incrementalrelayfee"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("difficulty"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("probability"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("percentage"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("fee_rate"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    // Port numbers
    CategoryRule {
        rpc_type: "number",
        pattern: Some("port"),
        category: BitcoinRpcType::Port,
        exact: false,
    },
    // Small integers (u32)
    CategoryRule {
        rpc_type: "number",
        pattern: Some("nrequired"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("minconf"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("maxconf"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("locktime"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("version"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("verbosity"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("checklevel"),
        category: BitcoinRpcType::SmallInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("n"),
        category: BitcoinRpcType::SmallInteger,
        exact: true,
    },
    // 7. Large integers (u64)
    CategoryRule {
        rpc_type: "number",
        pattern: Some("blocks"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("nblocks"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("maxtries"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("height"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("count"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("index"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("size"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("time"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("conf_target"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("skip"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("nodeid"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("peer_id"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("wait"),
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    // Hex types
    CategoryRule {
        rpc_type: "hex",
        pattern: Some("txid"),
        category: BitcoinRpcType::BitcoinTxid,
        exact: false,
    },
    CategoryRule {
        rpc_type: "hex",
        pattern: Some("blockhash"),
        category: BitcoinRpcType::BitcoinBlockHash,
        exact: false,
    },
    CategoryRule {
        rpc_type: "hex",
        pattern: None,
        category: BitcoinRpcType::String,
        exact: false,
    },
    // Array types
    CategoryRule {
        rpc_type: "array",
        pattern: Some("keys"),
        category: BitcoinRpcType::StringArray,
        exact: false,
    },
    CategoryRule {
        rpc_type: "array",
        pattern: Some("addresses"),
        category: BitcoinRpcType::StringArray,
        exact: false,
    },
    CategoryRule {
        rpc_type: "array",
        pattern: Some("wallets"),
        category: BitcoinRpcType::StringArray,
        exact: false,
    },
    CategoryRule {
        rpc_type: "array",
        pattern: Some("stats"),
        category: BitcoinRpcType::StringArray,
        exact: false,
    },
    CategoryRule {
        rpc_type: "array",
        pattern: Some("txids"),
        category: BitcoinRpcType::TxidArray,
        exact: false,
    },
    CategoryRule {
        rpc_type: "array",
        pattern: None,
        category: BitcoinRpcType::GenericArray,
        exact: false,
    },
    // Object types - specific patterns first
    CategoryRule {
        rpc_type: "object",
        pattern: Some("options"),
        category: BitcoinRpcType::GenericObject,
        exact: false,
    },
    CategoryRule {
        rpc_type: "object",
        pattern: Some("query_options"),
        category: BitcoinRpcType::GenericObject,
        exact: false,
    },
    CategoryRule {
        rpc_type: "object",
        pattern: None,
        category: BitcoinRpcType::GenericObject,
        exact: false,
    },
    // Specific floating-point fields that should be f64
    CategoryRule {
        rpc_type: "number",
        pattern: Some("verificationprogress"),
        category: BitcoinRpcType::Float,
        exact: false,
    },
    // Catchall for remaining number fields
    CategoryRule {
        rpc_type: "number",
        pattern: None,
        category: BitcoinRpcType::LargeInteger,
        exact: false,
    },
    // Dummy fields (for testing)
    CategoryRule {
        rpc_type: "string",
        pattern: Some("dummy"),
        category: BitcoinRpcType::Dummy,
        exact: false,
    },
    CategoryRule {
        rpc_type: "number",
        pattern: Some("dummy"),
        category: BitcoinRpcType::Dummy,
        exact: false,
    },
    // Fallback for unknown types
    CategoryRule {
        rpc_type: "*",
        pattern: None,
        category: BitcoinRpcType::Unknown,
        exact: false,
    },
];
