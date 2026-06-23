use std::{env, error::Error, fs::File};

use io_buffers::{buf_read::BufRead, buf_reader::BufReader};

struct Count {
    bytes: u64,
    lines: u64,
    words: u64,
}

fn count<R>(mut reader: R) -> Result<Count, Box<dyn Error>>
where
    R: BufRead,
{
    let mut count = Count {
        bytes: 0,
        lines: 0,
        words: 0,
    };

    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }

        count.bytes += n as u64;
        count.words += line.split_whitespace().count() as u64;
        if line.ends_with('\n') {
            count.lines += 1;
        }
    }

    Ok(count)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or("usage: wc <file>")?;
    let file = File::open(&path).map_err(|e| format!("cannot open {path}: {e}"))?;
    let reader = BufReader::new(file);
    let c = count(reader)?;
    println!("{:>8}{:>8}{:>8} {}", c.lines, c.words, c.bytes, path);
    Ok(())
}
