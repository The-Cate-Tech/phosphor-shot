# Where this comes from

The Rust version of libfacedetection, from the folder `rust/` of
https://github.com/ShiqiYu/libfacedetection at commit
6e55db2de7f008c093048cc69384d98780a60cb4 (2026-12-19). Copyright Shiqi Yu, BSD-3-Clause, see LICENSE.
It isn't on crates.io, so it is carried here.

`src/` is unchanged, except that the unused C interface `ffi.rs` is left out. `Cargo.toml` was shortened.
The model's numbers are in `src/generated/model_data.rs` and are part of the same repository and licence.
The upstream README reports results on WIDER FACE, a research collection of photos. No photos are carried here.
