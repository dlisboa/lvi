# Benchmarks

Results of `cargo xtask bench` on the development machine (Apple Silicon, macOS 27).

## Phase 1 (2026-12-11)

| Measure | Value | Phase 1 target |
|---|---|---|
| release binary | 0.65 MB | < 2 MB |
| start-up to first frame | 5.9 ms | < 20 ms |
| peak RSS, 10 MB file | 34.0 MB | < 40 MB |

## Phase 2 (2026-12-11)

| Measure | Value | Phase 1 target |
|---|---|---|
| release binary | 1.93 MB | < 2 MB |
| start-up to first frame | 7.8 ms | < 20 ms |
| peak RSS, 10 MB file | 34.6 MB | < 40 MB |

The binary grew by the `regex` crate and the LSP client. With all `regex` features it was 2.17 MB;
ADR 0006 records the trimmed feature set. The spec sets no size limit for Phase 2 (Phase 3:
< 15 MB), but the Phase 1 limit still holds.
