use chrono::NaiveDateTime;
use serde::Deserialize;


pub fn parse_naive_datetime<'de, D>(de: D) -> Result<NaiveDateTime, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(de)?;
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S")
        .map_err(serde::de::Error::custom)
}

pub fn spendable_from_int<'de, D>(de: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(de)?;
    match s.as_str() {
        "1" | "true" => Ok(true),
        "0" | "-1" | "false" => Ok(false),
        other => Err(serde::de::Error::custom(format!(
            "invalid is_spendable value: {}",
            other
        ))),
    }
}