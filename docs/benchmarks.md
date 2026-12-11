# Benchmarks

Results of `cargo xtask bench` on the development machine (Apple Silicon, macOS 27).

## Phase 1 (2026-12-11)

| Measure | Value | Phase 1 target |
|---|---|---|
| release binary | 0.65 MB | < 2 MB |
| start-up to first frame | 5.9 ms | < 20 ms |
| peak RSS, 10 MB file | 34.0 MB | < 40 MB |
