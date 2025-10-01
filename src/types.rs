use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexEntry { 
    pub hash : String,
    pub filename: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Commit {
    pub hash: String,
    pub message: String,
    pub timestamp: u64,
    pub files: Vec<String>
}