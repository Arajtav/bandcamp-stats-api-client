use serde::{Deserialize, Deserializer};
use serde_repr::Deserialize_repr;

#[derive(Debug, Clone, Copy, Default)]
pub struct PurchaseData {
    pub downloads: i64,
    pub purchases: i64,
    pub sales: f64,
    pub shipping: f64,
    pub tax: f64,
}

impl<'de> Deserialize<'de> for PurchaseData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <(i64, i64, f64, f64, f64)>::deserialize(deserializer).map(|a| PurchaseData {
            downloads: a.0,
            purchases: a.1,
            sales: a.2,
            shipping: a.3,
            tax: a.4,
        })
    }
}

#[derive(Debug, Deserialize_repr, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
#[repr(u8)]
pub enum ItemKind {
    Track = 1,
    Album = 2,
    Discography = 3,
}

fn be_a_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(s) => Ok(s),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        other => Err(serde::de::Error::custom(format!(
            "unexpected type: {:?}",
            other
        ))),
    }
}

#[derive(Debug, Deserialize)]
pub struct PurchaseBreakout {
    pub band_id: i64,
    pub title: String,

    #[serde(rename = "kind")]
    pub item_kind: ItemKind,

    pub selling_band_id: i64,
    #[serde(deserialize_with = "be_a_string")]
    pub selling_band_mod_date: String,
    pub has_band_sales: bool,
    pub has_label_sales: bool,

    pub link: String,

    pub data: Vec<PurchaseData>,
}
