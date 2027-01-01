use std::io::{BufWriter, Write, stdout};

fn main() -> std::io::Result<()> {
    let mut out = BufWriter::new(stdout().lock());
    for i in 0..3_000_000 {
        writeln!(out, "{i}")?;
    }
    out.flush()
}
