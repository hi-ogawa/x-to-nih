# Task: Port tremolo.dsp to NIH-plug

## Goal

Port Guitarix `tremolo.dsp` (vactrol tremolo model) to a working NIH-plug VST3 plugin.

## Success Criteria

1. `cargo build --release` succeeds
2. `cargo xtask bundle x_to_nih_tremolo --release` produces `target/bundled/*.vst3`

## Current State

- Skeleton plugin exists in `src/lib.rs` (passthrough, no DSP)
- `tremolo.dsp` copied to `dsp/`
- Cargo workspace set up with nih_plug dependency

## Approach

### Phase 1: Verify Build

1. Run `cargo build --release` - fix any issues
2. Run `cargo xtask bundle x_to_nih_tremolo --release`
3. Confirm VST3 is generated

### Phase 2: Add Faust Integration

1. Add faust-build to `Cargo.toml` build-dependencies
2. Create `build.rs` using pattern from `refs/lamb-rs/build.rs`
3. Generate Rust DSP from `dsp/tremolo.dsp`
4. Wire generated DSP into plugin's `process()` method
5. Map Faust parameters to NIH-plug params

## Reference Files

```
refs/nih-plug/plugins/examples/gain/     # Minimal plugin template
refs/lamb-rs/build.rs                    # Faust build.rs pattern
refs/lamb-rs/src/lib.rs                  # NIH-plug + Faust wiring
refs/guitarix/trunk/src/LV2/faust/       # More Faust DSP files
refs/rust-faust/faust-build/             # faust-build crate docs
```

## Progress Log

### 2026-01-18

- Initial scaffold created
- Skeleton plugin in `src/lib.rs` with tremolo params (freq, depth, wet_dry)
- `dsp/tremolo.dsp` copied from guitarix

---

## Status

**Done:**

- Project scaffold
- Cargo workspace with nih_plug
- xtask for bundling
- tremolo.dsp copied

**Remaining:**

- [ ] Verify build works
- [ ] Add faust-build integration
- [ ] Wire DSP into process()
- [ ] Test in DAW

**Blockers:** None
