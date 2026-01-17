# Approach: LV2 to VST3 Plugin Porting

## Goal

- DSP algorithm = pure math, copy verbatim, don't verify
- API integration = agent researches and ports
- Build system = agent can verify compilation passes
- Manual testing = human verifies audio at the end

## Key Insight: Faust Changes Everything

**Guitarix plugins use Faust DSP** - a high-level functional DSP language.

Faust compiles to multiple backends including **Rust**. This means:

```
Traditional porting:  C++ DSP code  →  manually translate  →  Rust
Faust porting:        Faust .dsp   →  faust-build crate   →  Rust (auto)
```

**Agent task simplifies to**:

1. Copy `.dsp` file from guitarix
2. Set up `build.rs` with faust-build
3. Write NIH-plug parameter mapping (boilerplate)
4. `cargo build` verifies everything

**No manual DSP translation** - Faust compiler does it.

## Candidate Plugins

### Tier 1: Simple (good first target)

| Plugin           | Lines | Description          |
| ---------------- | ----- | -------------------- |
| `tremolo.dsp`    | 48    | Vactrol tremolo      |
| `bassbooster.dsp`| ~30   | Simple bass boost    |
| `echo.dsp`       | ~50   | Basic delay          |

### Tier 2: Medium

| Plugin           | Lines | Description          |
| ---------------- | ----- | -------------------- |
| `distortion.dsp` | 137   | Multi-band distortion|
| `compressor.dsp` | ~100  | Compressor           |
| `chorus.dsp`     | ~80   | Chorus effect        |

## Build Verification

Agent verifies with Cargo:

```bash
cargo build --release 2>&1 | tee build.log
cargo xtask bundle plugin_name --release
test -d target/bundled/*.vst3 && echo "SUCCESS"
```

Human verifies:

- Load VST3 in DAW
- Play audio through it
- Does it sound correct?
