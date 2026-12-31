use sha2::{Digest, Sha256};
use std::{env, error::Error, fs::File, io::Read};

fn main() -> Result<(), Box<dyn Error>> {
    let mut file = File::open(env::args().nth(1).ok_or("no file")?)?;
    let mut hash = Sha256::new();
    let mut part = vec![0; 1 << 18];
    loop {
        let size = file.read(&mut part)?;
        if size == 0 {
            break;
        }
        hash.update(&part[..size]);
    }
    let digits: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    println!("{digits}");
    Ok(())
}
