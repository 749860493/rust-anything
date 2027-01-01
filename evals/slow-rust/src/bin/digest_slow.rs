use sha2_old::{Digest, Sha256};

fn main() {
    let data: Vec<u8> = (0..=255).collect::<Vec<u8>>().repeat(4_000_000);
    let digest = Sha256::digest(&data);
    println!(
        "{}",
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
}
