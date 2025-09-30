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

        if let Some(type_str) = &arg.type_str {
            if type_str.iter().any(|s| s.contains("hash_or_height")) {
                return ("HashOrHeight", !arg.required);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_rust_type() {
        assert_eq!(BitcoinRpcType::String.to_rust_type(), "String");
        assert_eq!(BitcoinRpcType::Boolean.to_rust_type(), "bool");
        assert_eq!(BitcoinRpcType::Null.to_rust_type(), "()");
        assert_eq!(BitcoinRpcType::BitcoinTxid.to_rust_type(), "bitcoin::Txid");
        assert_eq!(BitcoinRpcType::BitcoinBlockHash.to_rust_type(), "bitcoin::BlockHash");
        assert_eq!(BitcoinRpcType::BitcoinAmount.to_rust_type(), "bitcoin::Amount");
        assert_eq!(BitcoinRpcType::BitcoinAddress.to_rust_type(), "bitcoin::Address");
        assert_eq!(BitcoinRpcType::HashOrHeight.to_rust_type(), "HashOrHeight");
        assert_eq!(BitcoinRpcType::Port.to_rust_type(), "u16");
        assert_eq!(BitcoinRpcType::SmallInteger.to_rust_type(), "u32");
        assert_eq!(BitcoinRpcType::LargeInteger.to_rust_type(), "u64");
        assert_eq!(BitcoinRpcType::Float.to_rust_type(), "f64");
        assert_eq!(BitcoinRpcType::TxidArray.to_rust_type(), "Vec<bitcoin::Txid>");
        assert_eq!(BitcoinRpcType::StringArray.to_rust_type(), "Vec<String>");
        assert_eq!(BitcoinRpcType::GenericArray.to_rust_type(), "Vec<serde_json::Value>");
        assert_eq!(
            BitcoinRpcType::BitcoinObject.to_rust_type(),
            "serde_json::Map<String, serde_json::Value>"
        );
        assert_eq!(BitcoinRpcType::GenericObject.to_rust_type(), "serde_json::Value");
        assert_eq!(BitcoinRpcType::Dummy.to_rust_type(), "String");
        assert_eq!(BitcoinRpcType::Unknown.to_rust_type(), "serde_json::Value");
    }

    #[test]
    fn test_is_optional_by_default() {
        assert!(!BitcoinRpcType::String.is_optional_by_default());
        assert!(BitcoinRpcType::Dummy.is_optional_by_default());
    }

    #[test]
    fn test_bitcoin_amount_deserializer_attribute() {
        let attr = BitcoinRpcType::BitcoinAmount.bitcoin_amount_deserializer_attribute();
        assert!(attr.is_some());
        assert!(attr.unwrap().contains("amount_from_btc_float"));
        assert!(BitcoinRpcType::Float.bitcoin_amount_deserializer_attribute().is_none());
    }

    #[test]
    fn test_description() {
        assert_eq!(BitcoinRpcType::String.description(), "Generic string values");
        assert_eq!(BitcoinRpcType::Boolean.description(), "Boolean true/false values");
        assert_eq!(BitcoinRpcType::Null.description(), "Null/empty values");
        assert!(BitcoinRpcType::BitcoinTxid.description().contains("transaction"));
        assert!(BitcoinRpcType::BitcoinBlockHash.description().contains("block hash"));
        assert!(BitcoinRpcType::BitcoinAmount.description().contains("satoshis"));
        assert!(BitcoinRpcType::BitcoinAddress.description().contains("addresses"));
        assert!(BitcoinRpcType::HashOrHeight.description().contains("block hash or block height"));
        assert!(BitcoinRpcType::Port.description().contains("Network port numbers"));
        assert!(BitcoinRpcType::SmallInteger.description().contains("u32"));
        assert!(BitcoinRpcType::LargeInteger.description().contains("u64"));
        assert!(BitcoinRpcType::Float.description().contains("Floating-point values"));
        assert!(BitcoinRpcType::TxidArray.description().contains("transaction IDs"));
        assert!(BitcoinRpcType::StringArray.description().contains("strings"));
        assert!(BitcoinRpcType::GenericArray.description().contains("dynamic content"));
        assert!(BitcoinRpcType::BitcoinObject.description().contains("Bitcoin objects"));
        assert!(BitcoinRpcType::GenericObject.description().contains("JSON objects"));
        assert!(BitcoinRpcType::Dummy.description().contains("dummy fields"));
        assert!(BitcoinRpcType::Unknown.description().contains("Unknown"));
    }

    #[test]
    fn test_categorize() {
        // Test all basic types
        assert_eq!(TypeRegistry::categorize("string", "anything"), BitcoinRpcType::String);
        assert_eq!(TypeRegistry::categorize("boolean", "anything"), BitcoinRpcType::Boolean);
        assert_eq!(TypeRegistry::categorize("null", "anything"), BitcoinRpcType::Null);

        // Test Bitcoin-specific string types
        assert_eq!(TypeRegistry::categorize("string", "txid"), BitcoinRpcType::BitcoinTxid);
        assert_eq!(
            TypeRegistry::categorize("string", "blockhash"),
            BitcoinRpcType::BitcoinBlockHash
        );

        // Test hash_or_height patterns
        assert_eq!(
            TypeRegistry::categorize("string", "hash_or_height"),
            BitcoinRpcType::HashOrHeight
        );
        assert_eq!(
            TypeRegistry::categorize("number", "hash_or_height"),
            BitcoinRpcType::HashOrHeight
        );
        assert_eq!(TypeRegistry::categorize("*", "hash_or_height"), BitcoinRpcType::HashOrHeight);

        // Test amount types
        assert_eq!(TypeRegistry::categorize("number", "amount"), BitcoinRpcType::BitcoinAmount);
        assert_eq!(TypeRegistry::categorize("number", "balance"), BitcoinRpcType::BitcoinAmount);

        // Test amount type with special patterns
        assert_eq!(TypeRegistry::categorize("amount", "balance"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("amount", "fee_rate"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("amount", "relayfee"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("amount", "maxburnamount"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("amount", "incrementalfee"), BitcoinRpcType::Float);
        assert_eq!(
            TypeRegistry::categorize("amount", "incrementalrelayfee"),
            BitcoinRpcType::Float
        );
        assert_eq!(TypeRegistry::categorize("amount", "estimated_feerate"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("amount", "maxfeerate"), BitcoinRpcType::Float);

        // Test fallback amount type
        assert_eq!(
            TypeRegistry::categorize("amount", "anything_else"),
            BitcoinRpcType::BitcoinAmount
        );

        // Test fee and rate patterns
        assert_eq!(TypeRegistry::categorize("number", "fee"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "rate"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "feerate"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "maxfeerate"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "maxburnamount"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "relayfee"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "incrementalfee"), BitcoinRpcType::Float);
        assert_eq!(
            TypeRegistry::categorize("number", "incrementalrelayfee"),
            BitcoinRpcType::Float
        );
        assert_eq!(TypeRegistry::categorize("number", "difficulty"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "probability"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "percentage"), BitcoinRpcType::Float);
        assert_eq!(TypeRegistry::categorize("number", "fee_rate"), BitcoinRpcType::Float);
        assert_eq!(
            TypeRegistry::categorize("number", "verificationprogress"),
            BitcoinRpcType::Float
        );

        // Test port numbers
        assert_eq!(TypeRegistry::categorize("number", "port"), BitcoinRpcType::Port);

        // Test small integers
        assert_eq!(TypeRegistry::categorize("number", "nrequired"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "minconf"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "maxconf"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "locktime"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "version"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "verbosity"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "checklevel"), BitcoinRpcType::SmallInteger);
        assert_eq!(TypeRegistry::categorize("number", "n"), BitcoinRpcType::SmallInteger);

        // Test large integers
        assert_eq!(TypeRegistry::categorize("number", "blocks"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "nblocks"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "maxtries"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "height"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "count"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "index"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "size"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "time"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "conf_target"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "skip"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "nodeid"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "peer_id"), BitcoinRpcType::LargeInteger);
        assert_eq!(TypeRegistry::categorize("number", "wait"), BitcoinRpcType::LargeInteger);

        // Test hex types
        assert_eq!(TypeRegistry::categorize("hex", "txid"), BitcoinRpcType::BitcoinTxid);
        assert_eq!(TypeRegistry::categorize("hex", "blockhash"), BitcoinRpcType::BitcoinBlockHash);
        assert_eq!(TypeRegistry::categorize("hex", "anything"), BitcoinRpcType::String);

        // Test array types
        assert_eq!(TypeRegistry::categorize("array", "keys"), BitcoinRpcType::StringArray);
        assert_eq!(TypeRegistry::categorize("array", "addresses"), BitcoinRpcType::StringArray);
        assert_eq!(TypeRegistry::categorize("array", "wallets"), BitcoinRpcType::StringArray);
        assert_eq!(TypeRegistry::categorize("array", "stats"), BitcoinRpcType::StringArray);
        assert_eq!(TypeRegistry::categorize("array", "txids"), BitcoinRpcType::TxidArray);
        assert_eq!(TypeRegistry::categorize("array", "anything"), BitcoinRpcType::GenericArray);

        // Tie-break: both "stats" and "txids" have equal pattern length (5)
        // StringArray is more general and safer than TxidArray so when field
        // names are ambiguous, default to the more permissive, StringArray type
        assert_eq!(TypeRegistry::categorize("array", "statstxids"), BitcoinRpcType::StringArray);

        // Test object types
        assert_eq!(TypeRegistry::categorize("object", "options"), BitcoinRpcType::GenericObject);
        assert_eq!(
            TypeRegistry::categorize("object", "query_options"),
            BitcoinRpcType::GenericObject
        );
        assert_eq!(TypeRegistry::categorize("object", "anything"), BitcoinRpcType::GenericObject);

        // Test dummy fields
        assert_eq!(TypeRegistry::categorize("string", "dummy"), BitcoinRpcType::Dummy);
        assert_eq!(TypeRegistry::categorize("number", "dummy"), BitcoinRpcType::Dummy);

        // Test fallback for unknown types
        assert_eq!(TypeRegistry::categorize("unknown", "anything"), BitcoinRpcType::Unknown);
        assert_eq!(TypeRegistry::categorize("*", "anything"), BitcoinRpcType::Unknown);
    }

    #[test]
    fn test_categorize_argument() {
        let arg = BtcArgument {
            type_: "string".to_string(),
            names: vec!["txid".to_string()],
            required: true,
            type_str: None,
            description: String::new(),
            oneline_description: String::new(),
            also_positional: false,
            hidden: false,
        };
        assert_eq!(TypeRegistry::categorize_argument(&arg), BitcoinRpcType::BitcoinTxid);
    }

    #[test]
    fn test_categorize_result() {
        // Uses description when key_name is empty
        let res = BtcResult {
            type_: "number".to_string(),
            key_name: String::new(),
            description: "height".to_string(),
            required: true,
            optional: false,
            skip_type_check: false,
            condition: String::new(),
            inner: vec![],
        };
        assert_eq!(TypeRegistry::categorize_result(&res), BitcoinRpcType::LargeInteger);
    }

    #[test]
    fn test_map() {
        let (ty, opt) = TypeRegistry::map("number", "maxburnamount");
        assert_eq!(ty, "f64");
        assert!(!opt);
    }

    #[test]
    fn test_map_argument_type() {
        // Special case: type_str containing "hash_or_height"
        let arg = BtcArgument {
            type_: "string".to_string(),
            names: vec!["hash_or_height".to_string()],
            required: false,
            type_str: Some(vec!["hash_or_height".to_string()]),
            description: String::new(),
            oneline_description: String::new(),
            also_positional: false,
            hidden: false,
        };
        let (ty, opt) = TypeRegistry::map_argument_type(&arg);
        assert_eq!(ty, "HashOrHeight");
        assert!(opt);

        // Fallback path without special type_str
        let arg2 = BtcArgument {
            type_: "number".to_string(),
            names: vec!["nrequired".to_string()],
            required: true,
            type_str: None,
            description: String::new(),
            oneline_description: String::new(),
            also_positional: false,
            hidden: false,
        };
        let (ty2, opt2) = TypeRegistry::map_argument_type(&arg2);
        assert_eq!(ty2, "u32");
        assert!(!opt2);

        // When required is false and category is not optional-by-default, optional should be true
        let arg3 = BtcArgument {
            type_: "number".to_string(),
            names: vec!["nrequired".to_string()],
            required: false,
            type_str: None,
            description: String::new(),
            oneline_description: String::new(),
            also_positional: false,
            hidden: false,
        };
        let (_ty3, opt3) = TypeRegistry::map_argument_type(&arg3);
        assert!(opt3);
    }

    #[test]
    fn test_map_result_type() {
        // Special case: all result fields of type "amount" are f64
        let res_amount = BtcResult {
            type_: "amount".to_string(),
            key_name: "balance".to_string(),
            description: "balance".to_string(),
            required: false,
            optional: true,
            skip_type_check: false,
            condition: String::new(),
            inner: vec![],
        };
        let (ty_a, opt_a) = TypeRegistry::map_result_type(&res_amount);
        assert_eq!(ty_a, "f64");
        assert!(opt_a);

        // General mapping + required handling
        let res = BtcResult {
            type_: "number".to_string(),
            key_name: "nrequired".to_string(),
            description: "nrequired".to_string(),
            required: true,
            optional: false,
            skip_type_check: false,
            condition: String::new(),
            inner: vec![],
        };
        let (ty, opt) = TypeRegistry::map_result_type(&res);
        assert_eq!(ty, "u32");
        assert!(!opt);

        // When required is false and category is not optional-by-default, optional should be true
        let res2 = BtcResult {
            type_: "number".to_string(),
            key_name: "nrequired".to_string(),
            description: "nrequired".to_string(),
            required: false,
            optional: false,
            skip_type_check: false,
            condition: String::new(),
            inner: vec![],
        };
        let (_ty2, opt2) = TypeRegistry::map_result_type(&res2);
        assert!(opt2);
    }

    #[test]
    fn test_normalize() {
        assert_eq!(normalize(" Fee-Rate _ X"), "feeratex");
        assert_eq!(normalize("Hash_Or_Height"), "hashorheight");
    }
}
