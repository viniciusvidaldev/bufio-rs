use std::io::{Error, ErrorKind, Result};

use crate::write::Write;

const DEFAULT_BUF_SIZE: usize = 8192; // 8KiB

pub struct BufWriter<W: Write> {
    buf: Vec<u8>,
    inner: W,
    // used to control wether it should call flush_buf on
    // BufWriter Drop
    panicked: bool,
}

impl<W: Write> BufWriter<W> {
    pub fn new(inner: W) -> Self {
        Self::with_capacity(DEFAULT_BUF_SIZE, inner)
    }

    pub fn with_capacity(capacity: usize, inner: W) -> Self {
        Self {
            buf: Vec::with_capacity(capacity),
            inner,
            panicked: false,
        }
    }
}

impl<W: Write> Write for BufWriter<W> {
    fn write(&mut self, data: &[u8]) -> Result<usize> {
        // If the incoming data won't fit in the remaining space, drain first.
        if self.buf.len() + data.len() > self.buf.capacity() {
            self.flush_buf()?;
        }

        // if data is bigger than buf.cap, then there's no advantage in writting
        // it to the buffer. Just hand it to inner directly
        if data.len() >= self.buf.capacity() {
            self.inner.write(data)
        } else {
            self.buf.extend_from_slice(data);
            Ok(data.len())
        }
    }

    fn flush(&mut self) -> Result<()> {
        self.flush_buf()?;
        self.inner.flush()
    }
}

impl<W: Write> BufWriter<W> {
    fn flush_buf(&mut self) -> Result<()> {
        struct BufGuard<'a> {
            buf: &'a mut Vec<u8>,
            written: usize,
        }

        impl<'a> Drop for BufGuard<'a> {
            fn drop(&mut self) {
                if self.written > 0 {
                    self.buf.drain(..self.written);
                }
            }
        }

        let len = self.buf.len();
        let mut g = BufGuard {
            buf: &mut self.buf,
            written: 0,
        };

        while g.written < len {
            self.panicked = true;
            let n = self.inner.write(&g.buf[g.written..]);
            self.panicked = false;

            match n {
                Ok(0) => {
                    return Err(Error::new(
                        ErrorKind::WriteZero,
                        "failed to write the buffered data",
                    ));
                }

                Ok(n) => g.written += n,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }

        Ok(())
        // guard drops here -> drains the delivered prefix on every exit path
    }
}

impl<W: Write> Drop for BufWriter<W> {
    fn drop(&mut self) {
        if !self.panicked {
            let _ = self.flush_buf();
        }
    }
}
