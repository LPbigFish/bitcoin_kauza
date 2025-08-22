use std::cell::RefCell;

use chrono::NaiveDateTime;
use serde::Deserialize;
use serde_aux::prelude::*;

use crate::output::TxOutputRow;

use crate::serde_shared_logic::parse_naive_datetime;

pub type Satoshis = u64;

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct TxRow {
    #[serde(rename = "block_id")]
    pub block_id: u64,

    #[serde(rename = "hash")]
    pub hash: String,

    #[serde(rename = "time",deserialize_with = "parse_naive_datetime")]
    pub time: NaiveDateTime,

    #[serde(rename = "size")]
    pub size: u32,

    #[serde(rename = "weight")]
    pub weight: u32,

    #[serde(rename = "version")]
    pub version: i32,

    #[serde(rename = "lock_time")]
    pub lock_time: u32,

    #[serde(
        rename = "is_coinbase",
        deserialize_with = "deserialize_bool_from_anything"
    )]
    pub is_coinbase: bool,

    #[serde(
        rename = "has_witness",
        deserialize_with = "deserialize_bool_from_anything"
    )]
    pub has_witness: bool,

    #[serde(rename = "input_count")]
    pub input_count: u32,

    #[serde(rename = "output_count")]
    pub output_count: u32,

    #[serde(skip)]
    pub outputs: RefCell<Vec<TxOutputRow>>,

    #[serde(rename = "input_total")]
    pub input_total: Satoshis,

    #[serde(rename = "input_total_usd")]
    pub input_total_usd: f64,

    #[serde(rename = "output_total")]
    pub output_total: Satoshis,

    #[serde(rename = "output_total_usd")]
    pub output_total_usd: f64,

    #[serde(rename = "fee")]
    pub fee: Satoshis,

    #[serde(rename = "fee_usd")]
    pub fee_usd: f64,

    #[serde(rename = "fee_per_kb")]
    pub fee_per_kb: f64,

    #[serde(rename = "fee_per_kb_usd")]
    pub fee_per_kb_usd: f64,

    #[serde(rename = "fee_per_kwu")]
    pub fee_per_kwu: f64,

    #[serde(rename = "fee_per_kwu_usd")]
    pub fee_per_kwu_usd: f64,

    #[serde(rename = "cdd_total")]
    pub cdd_total: f64,
}