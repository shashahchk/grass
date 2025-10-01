use std::fs;
use std::io::{self, Write};
use std::path::Path;
use crate::constants::*;


pub fn init_repo() -> io::Result<()> {
    if Path::new(".grass th").exists() {
        println!("Repository already initialized");
        return Ok(());
    }
   println!("initializing repository");

   fs::create_dir(".grass")?;
   
   let mut commits_f = fs::File::create(COMMITS_FILE)?;

   let mut index_f = fs::File::create(INDEX_FILE)?;
   commits_f.write_all(b"[]")?;
   index_f.write_all(b"[]")?;

   fs::create_dir(OBJECTS_DIR)?;

   Ok(())
}