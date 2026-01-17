# x-to-nih

Porting Linux audio plugins to VST3/CLAP using NIH-plug (Rust).

**Experiment in agent-driven development** - see [research task](https://github.com/hi-ogawa/llm-tasks/tree/main/2026-01-17-agent-driven-dev) for methodology.

## Goal

Port Guitarix Faust DSP effects to cross-platform VST3 plugins using:

- **NIH-plug**: Rust plugin framework
- **faust-build**: Compile `.dsp` files to Rust

## Current Target

`tremolo.dsp` - vactrol tremolo model (48 lines)

## Build

```bash
cargo build --release
cargo xtask bundle x_to_nih_tremolo --release
```

Output: `target/bundled/*.vst3`

## Structure

```
PROMPT.md          # Instructions for Ralph loop
src/lib.rs         # NIH-plug wrapper
dsp/               # Faust DSP files
xtask/             # Bundle tooling
```

## References

Local clones in `llm-tasks/2026-01-17-agent-driven-dev/refs/`:

- `nih-plug` - framework + examples (gain example is minimal template)
- `guitarix` - Faust DSP source at `trunk/src/LV2/faust/`
- `lamb-rs` - production NIH-plug + Faust + VIZIA example
- `rust-faust` - faust-build crate
