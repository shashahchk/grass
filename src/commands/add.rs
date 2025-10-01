use std::fs::{self};
use std::io::{self, Write};
use sha2::{Sha256, Digest};
use hex;
use serde_json;
use crate::types::IndexEntry;

pub fn add_file(filepath: String) -> io::Result<()> {
    println!("attempting to add file {}", filepath);

    let data = fs::read(&filepath)?;
 
    // compute hash
    println!("computing hash for file data");
    let mut hasher = Sha256::new();
    hasher.update(&data);
    let h = hex::encode(hasher.finalize());

    // write object data to ".grass/objects/{h}"
    println!("writing object data to objects");
    let obj_path = format!(".grass/objects/{}", h);
    let mut data_f = fs::File::create_new(&obj_path)?;
    data_f.write_all(&data)?;

    println!("writing metadata to index");
    let mut index_f : Vec<IndexEntry>= serde_json::from_reader(fs::File::open(".grass/index.json")?)?;
    index_f.push(IndexEntry { hash: h.clone(), filename: filepath.clone()});

   let f = fs::File::create(".grass/index.json")?;
    serde_json::to_writer_pretty(f, &index_f)?;
     
     Ok(())
}