mod file_mapping;
mod file_extraction;

use file_mapping::map_file;
use file_extraction::extract_file;

const MAX_BMP_SIZE: u32 = 500 * 1024 * 1024; // 500MB
const FILE_NAME_IN: &str = "../../data/fedata.dat";    
const FILE_NAME_OUT: &str = "../../data/images_fedata/hedz_image";    

fn main() -> std::io::Result<()> {
    let data = map_file(FILE_NAME_IN)?;

    for (i, window) in data.windows(2).enumerate()
    {
        if window == b"BM" { 
            if i + 6 <= data.len()
            {
                let file_name_out = format!("{}_{}.bmp", FILE_NAME_OUT, i);
                let size_bytes = &data[i + 2..i + 6];
                let file_size = u32::from_le_bytes(size_bytes.try_into().unwrap());

                if file_size as usize <= data.len() - i && file_size > 54 && file_size <= MAX_BMP_SIZE 
                {
                    if file_extraction::extract_file(&file_name_out, &data, i, file_size as usize).is_ok()
                    {
                        println!("File written to {}", file_name_out);
                    }
                }
            } 
        }
    }

    return Ok(())
}
