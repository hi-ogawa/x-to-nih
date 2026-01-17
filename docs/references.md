# References

## Local refs/ Directory

Clone these into `refs/` for local context:

```bash
# NIH-plug framework + examples
git clone --depth 1 https://github.com/robbert-vdh/nih-plug refs/nih-plug

# Faust DSP source (Guitarix)
git clone --depth 1 https://github.com/brummer10/guitarix refs/guitarix

# Production NIH-plug + Faust example
git clone --depth 1 https://github.com/magnetophon/lamb-rs refs/lamb-rs

# Faust → Rust tooling
git clone --depth 1 https://github.com/Frando/rust-faust refs/rust-faust
```

## What to Look At

| Ref          | Focus                                              |
| ------------ | -------------------------------------------------- |
| **nih-plug** | `plugins/examples/gain/` - minimal plugin template |
| **guitarix** | `trunk/src/LV2/faust/` - 100+ Faust DSP files      |
| **lamb-rs**  | `build.rs` + `src/lib.rs` - Faust + NIH-plug pattern|
| **rust-faust**| `faust-build/` - build.rs integration             |

## Faust + NIH-plug Pattern

From lamb-rs `build.rs`:

```rust
faust_build::FaustBuilder::new("dsp/lamb-rs.dsp", "src/dsp.rs")
    .set_use_double(true)
    .build();
```

Generated code provides:
- `struct Dsp` with `init()`, `compute()`, `get_param()`, `set_param()`
- NIH-plug wrapper just calls `dsp.compute(count, inputs, outputs)`

## NIH-plug Examples

| Example                  | What to Learn                    |
| ------------------------ | -------------------------------- |
| `plugins/examples/gain`  | Minimal plugin, param smoothing  |
| `plugins/examples/stft`  | FFT/spectral processing          |
| `plugins/crisp`          | Production plugin, saturation    |

## Sources

- [NIH-plug](https://github.com/robbert-vdh/nih-plug)
- [Guitarix](https://github.com/brummer10/guitarix)
- [lamb-rs](https://github.com/magnetophon/lamb-rs)
- [rust-faust](https://github.com/Frando/rust-faust)
