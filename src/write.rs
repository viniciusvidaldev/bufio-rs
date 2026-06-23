use std::io::{self, Result};

pub trait Write {
    fn write(&mut self, buf: &[u8]) -> Result<usize>;
    fn flush(&mut self) -> Result<()>;

    fn write_all(&mut self, mut buf: &[u8]) -> Result<()> {
        while !buf.is_empty() {
            match self.write(buf)? {
                0 => {
                    return Err(io::Error::new(
                        io::ErrorKind::WriteZero,
                        "failed to write whole buffer",
                    ));
                }
                n => buf = &buf[n..],
            }
        }
        Ok(())
    }
}

impl<T: io::Write> Write for T {
    fn write(&mut self, out: &[u8]) -> Result<usize> {
        io::Write::write(self, out)
    }

    fn flush(&mut self) -> Result<()> {
        io::Write::flush(self)
    }
}
