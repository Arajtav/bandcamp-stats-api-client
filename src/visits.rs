use std::collections::HashMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct VisitBreakout {
    pub total: u64,
    pub referer_id: Option<i64>,
    pub url: String,
    pub generic: bool,
    pub host: String,
    pub terms: String,

    pub data: HashMap<i64, Vec<u64>>,
}
