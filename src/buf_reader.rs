use std::{
    cmp,
    io::{self},
};

use crate::{buf_read::BufRead, read::Read};

const DEFAULT_BUF_SIZE: usize = 8192; // 8KiB

pub struct BufReader<R> {
    buf: Vec<u8>,
    // next unconsumed byte in buf
    // (bytes consumed from the current fill)
    pos: usize,
    // valid bytes currently
    // in buf (count from the last read)
    filled: usize,
    inner: R,
}

impl<R: Read> BufReader<R> {
    pub fn new(inner: R) -> Self {
        Self::with_capacity(DEFAULT_BUF_SIZE, inner)
    }

    pub fn with_capacity(capacity: usize, inner: R) -> Self {
        Self {
            buf: vec![0u8; capacity], // needs to fill here because R.read takes &mut [u8]
            inner,
            pos: 0,
            filled: 0,
        }
    }
}

impl<R: Read> Read for BufReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos == self.filled && out.len() >= self.buf.len() {
            return self.inner.read(out);
        }
        let rem = self.fill_buf()?;
        let n = cmp::min(rem.len(), out.len());
        out[..n].copy_from_slice(&rem[..n]);
        self.consume(n);
        Ok(n)
    }
}

impl<R: Read> BufRead for BufReader<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.pos == self.filled {
            self.filled = self.inner.read(&mut self.buf)?; // always write from index 0
            self.pos = 0;
        }

        Ok(&self.buf[self.pos..self.filled])
    }

    fn consume(&mut self, amount: usize) {
        self.pos = cmp::min(self.pos + amount, self.filled);
    }
}
