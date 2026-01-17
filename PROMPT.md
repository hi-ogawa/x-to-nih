# Agent Instructions

You are porting a Guitarix Faust DSP effect to a NIH-plug VST3 plugin.

## Current Task

Port `tremolo.dsp` to a working NIH-plug plugin.

## Success Criteria

1. `cargo build --release` succeeds
2. `cargo xtask bundle x_to_nih_tremolo --release` produces `target/bundled/*.vst3`

## Approach

### Phase 1: Minimal Plugin (no Faust yet)

1. Skeleton exists in `src/lib.rs` - verify `cargo build --release` works
2. Pattern reference: `refs/nih-plug/plugins/examples/gain/`

### Phase 2: Add Faust Integration

1. `tremolo.dsp` already copied to `dsp/`
2. Set up `build.rs` with faust-build (pattern: `refs/lamb-rs/build.rs`)
3. Wire generated DSP into plugin's `process()` method
4. Map Faust parameters to NIH-plug params

## References (local paths)

Read these for patterns - avoid web fetches:

```
refs/nih-plug/plugins/examples/gain/     # Minimal plugin template
refs/lamb-rs/build.rs                    # Faust build.rs pattern
refs/lamb-rs/src/lib.rs                  # NIH-plug + Faust wiring
refs/guitarix/trunk/src/LV2/faust/       # 100+ Faust DSP files
refs/rust-faust/faust-build/             # faust-build crate
```

See `docs/references.md` for clone commands if refs/ is empty.

## Constraints

- Use git deps for nih_plug (not local paths)
- Commit progress frequently with descriptive messages
- If stuck, document the issue in `ISSUES.md` and move on

## Git Workflow

After each meaningful change:

```bash
git add -A && git commit -m "descriptive message"
```

## Progress Log

Append notes here as you work:

---

