# io-buffers

A from-scratch reimplementation of Rust's `std::io` buffered I/O primitives, written to understand how they actually work.

## What's in here

- `Read` — `read`, `read_exact`, `read_to_end`, `read_to_string`, `take`. Blanket-impl'd for any `std::io::Read`.
- `Write` — `write`, `flush`, `write_all`. Blanket-impl'd for any `std::io::Write`.
- `BufRead` — `fill_buf`, `consume`, `read_until`, `skip_until`, `read_line`, `split`, `lines`.
- `BufReader<R>` — internal `pos` / `filled` cursor, 8 KiB default capacity, bypasses the buffer when the caller's slice is larger than the internal one.
- `BufWriter<W>` — flush-on-`Drop` guarded by a `panicked` flag, partial-write recovery via a `Drop`-based `BufGuard`, and the same large-write bypass.

## Demo binary

A small `wc` clone built on the custom traits:

```sh
cargo run --release -- <path>
```

Prints lines, words, and bytes — same columns as the real `wc`.
