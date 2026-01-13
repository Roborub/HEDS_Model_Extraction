use memmap2::Mmap;

use std::fs::File;
use std::io::{Write};

pub fn extract_file(file_name: &str, data: &Mmap, offset: usize, length: usize) -> std::io::Result<()>
{
   let mut file = File::create(file_name)?;
   file.write_all(&data[offset..offset + length])?;
   Ok(())
}
