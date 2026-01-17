# Agent Instructions

You are porting a Guitarix Faust DSP effect to a NIH-plug VST3 plugin.

## Current Task

Port `tremolo.dsp` to a working NIH-plug plugin.

## Success Criteria

1. `cargo build --release` succeeds
2. `cargo xtask bundle x_to_nih_tremolo --release` produces `target/bundled/*.vst3`

## Approach

### Phase 1: Minimal Plugin (no Faust yet)

1. Create a minimal NIH-plug gain plugin that compiles
2. Pattern: `refs/nih-plug/plugins/examples/gain/`
3. Verify build works

### Phase 2: Add Faust Integration

1. Copy `tremolo.dsp` from `refs/guitarix/trunk/src/LV2/faust/`
2. Set up `build.rs` with faust-build (pattern: `refs/lamb-rs/build.rs`)
3. Wire generated DSP into plugin's `process()` method
4. Map Faust parameters to NIH-plug params

## References (local paths)

Read these for patterns - avoid web fetches:

```
../llm-tasks/2026-01-17-agent-driven-dev/refs/nih-plug/plugins/examples/gain/
../llm-tasks/2026-01-17-agent-driven-dev/refs/lamb-rs/build.rs
../llm-tasks/2026-01-17-agent-driven-dev/refs/lamb-rs/src/lib.rs
../llm-tasks/2026-01-17-agent-driven-dev/refs/guitarix/trunk/src/LV2/faust/tremolo.dsp
../llm-tasks/2026-01-17-agent-driven-dev/refs/rust-faust/faust-build/
```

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

