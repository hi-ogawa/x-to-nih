# Agent Guide

## Quick Reference

| Command                                            | When               |
| -------------------------------------------------- | ------------------ |
| `cargo build --release`                            | After changes      |
| `cargo xtask bundle x_to_nih_tremolo --release`    | Build VST3/CLAP    |

Output: `target/bundled/*.vst3`

## Key Docs

| File                   | Purpose                            |
| ---------------------- | ---------------------------------- |
| `docs/approach.md`     | Faust → Rust porting strategy      |
| `docs/references.md`   | Reference repos and clone commands |
| `docs/YYYY-MM-DD-*.md` | Task-specific planning/notes       |

## Task Documents

For non-trivial work, create `docs/YYYY-MM-DD-<topic>.md` **before implementing**.

Task docs should enable **handoff to a fresh agent** - include enough context to continue without conversation history.

**Structure:**

- Problem context and approach
- Reference files/patterns to follow
- Implementation steps
- Progress log (append notes during work)
- **Status** (update before session ends):
  - What's done
  - What's remaining
  - Any blockers or open questions

To continue in fresh session: `Read docs/YYYY-MM-DD-<topic>.md and continue`

## Reference Code

See `docs/references.md` for clone commands.

Local references in `refs/` (gitignored):

| Ref          | Path                             | What to look at                |
| ------------ | -------------------------------- | ------------------------------ |
| nih-plug     | `refs/nih-plug`                  | `plugins/examples/gain/`       |
| lamb-rs      | `refs/lamb-rs`                   | `build.rs`, `src/lib.rs`       |
| guitarix     | `refs/guitarix`                  | `trunk/src/LV2/faust/*.dsp`    |
| rust-faust   | `refs/rust-faust`                | `faust-build/`                 |

## Conventions

- Use git deps for nih_plug (not local paths)
- Commit progress frequently with descriptive messages
- If stuck, document the issue in task doc and move on

## Git Workflow

1. Create feature branch before starting work
2. Commit logical changes separately
3. Confirm with user before committing
4. **Avoid force push** - accumulate commits instead
