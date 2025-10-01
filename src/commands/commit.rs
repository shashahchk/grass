use std::io::{ self };
use crate::types::Commit;
use std::time::{ SystemTime, UNIX_EPOCH };
use std::fs;
use crate::types::IndexEntry;
use sha2::{ Sha256, Digest };
use hex;
use crate::constants::*;

fn compute_commit_hash(message: &str, files: &[String], timestamp: u64) -> String {
    let mut hasher = Sha256::new();

    hasher.update(files.join(","));
    hasher.update(&message);
    let ts_bytes = timestamp.to_be_bytes();
    hasher.update(&ts_bytes);

    return hex::encode(hasher.finalize());
}

pub fn commit(message: String) -> io::Result<()> {
    let now = SystemTime::now();
    let timestamp = now
        .duration_since(UNIX_EPOCH)
        .expect("SystemTime before UNIX EPOCH!")
        .as_secs();

    let index_f: Vec<IndexEntry> = serde_json::from_reader(fs::File::open(".grass/index.json")?)?;
    let file_hashes: Vec<String> = index_f
        .iter()
        .map(|entry| entry.hash.clone())
        .collect();

    if file_hashes.is_empty() {
        println!("No files staged. Nothing to commit.");
        return Ok(());
    }
    let commit_entry = Commit {
        files: file_hashes.clone(),
        message: message.clone(),
        timestamp,
        hash: compute_commit_hash(&message, &file_hashes, timestamp),
    };

    let commits_file = fs::File::open(COMMITS_FILE)?;
    let mut commits: Vec<Commit> = serde_json::from_reader(commits_file)?;

    commits.push(commit_entry);

    // write updated commits
    let new_commits_file = fs::File::create(COMMITS_FILE)?;
    serde_json::to_writer_pretty(new_commits_file, &commits)?;

    // clear staging
    let index_file = fs::File::create(INDEX_FILE)?;
    serde_json::to_writer_pretty(index_file, &Vec::<IndexEntry>::new())?;

    println!("Commit successful");
    Ok(())
}
