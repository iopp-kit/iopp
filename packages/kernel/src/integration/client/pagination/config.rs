use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaginationStrategy {
    Cursor,
    Offset,
    PageToken,
    LinkHeader,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PaginatedListConfig {
    #[serde(default)]
    pub strategy: Option<PaginationStrategy>,
}