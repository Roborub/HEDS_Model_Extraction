use memmap2::Mmap;
use std::fs::File;

pub fn map_file(path: &str) -> std::io::Result<Mmap>
{
    let file = File::open(path)?;
    unsafe { Ok(Mmap::map(&file)?) }
}
