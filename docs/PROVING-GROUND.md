# Proving ground — math-anim-core

Hexagon rotated π/6, smoothstep: area 2.598076 → 2.424038 at t=0.5 (−6.7% dip, the known linear-morph shrink) → 2.598076; endpoints_exact=true; frame checksums identical Thor/ProArt.

Method: `cargo run --release --example proving` on Thor
(aarch64, cargo 1.100) and ProArt (x86_64), 2026-12-27, plus
`cargo test` (unit + doctest), `cargo clippy --all-targets --
-D warnings`, `cargo fmt --check`. Deterministic seeds throughout;
no wall-clock or network input, so numbers reproduce exactly.
