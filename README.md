# x-to-nih

Porting Linux audio plugins to VST3/CLAP using NIH-plug (Rust).

**Experiment in agent-driven development** - see [research task](https://github.com/hi-ogawa/llm-tasks/tree/main/2026-01-17-agent-driven-dev) for methodology.

## Goal

Port Guitarix Faust DSP effects to cross-platform VST3 plugins using:

- **NIH-plug**: Rust plugin framework
- **faust-build**: Compile `.dsp` files to Rust

## Build

```bash
cargo build --release
cargo xtask bundle x_to_nih_tremolo --release
```

Output: `target/bundled/*.vst3`

## Structure

```
AGENTS.md          # Agent guide (commands, conventions)
CLAUDE.md          # Points to AGENTS.md
docs/
  approach.md      # Faust → Rust porting strategy
  references.md    # Clone commands for refs/
  YYYY-MM-DD-*.md  # Task documents
src/lib.rs         # NIH-plug wrapper
dsp/               # Faust DSP files
refs/              # Reference repos (gitignored)
xtask/             # Bundle tooling
```

## References

Clone into `refs/` (see `docs/references.md`):

- `nih-plug` - framework + examples
- `guitarix` - Faust DSP source
- `lamb-rs` - NIH-plug + Faust example
- `rust-faust` - faust-build crate
