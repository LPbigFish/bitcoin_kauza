//block_id	transaction_hash	index	time	value	value_usd	recipient	type	script_hex	is_from_coinbase	is_spendable

use chrono::NaiveDateTime;
use serde::Deserialize;
use serde_aux::prelude::*;

use crate::serde_shared_logic::{parse_naive_datetime, spendable_from_int};

/// Satoshis (1 BTC = 100_000_000 sats)
pub type Satoshis = u64;

/// Transaction output row
#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct TxOutputRow {
    #[serde(rename = "block_id")]
    pub block_id: u64,

    #[serde(rename = "transaction_hash")]
    pub transaction_hash: String,

    #[serde(rename = "index")]
    pub index: u32,

    #[serde(rename = "time", deserialize_with = "parse_naive_datetime")]
    pub time: NaiveDateTime,

    #[serde(rename = "value")]
    pub value: Satoshis,

    #[serde(rename = "value_usd")]
    pub value_usd: f64,

    #[serde(rename = "recipient")]
    pub recipient: String,

    #[serde(rename = "type")]
    pub script_type: String,

    #[serde(rename = "script_hex")]
    pub script_hex: String,

    #[serde(
        rename = "is_from_coinbase",
        deserialize_with = "deserialize_bool_from_anything"
    )]
    pub is_from_coinbase: bool,

    #[serde(rename = "is_spendable", deserialize_with = "spendable_from_int")]
    pub is_spendable: bool,
}