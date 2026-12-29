## Summary
Briefly describe what this pull request changes and why.

## Checklist
- [ ] Follows permanent engineering principles in `AGENTS.md` (lightweight, offline, least privilege, no heavy UI frameworks).
- [ ] No unknown or unverified proprietary HID/Bluetooth commands added.
- [ ] Approximate battery levels are never reported as invented exact percentages.
- [ ] `cargo fmt --check` passes.
- [ ] `cargo check --locked` passes.
- [ ] `cargo clippy --locked --all-targets -- -D warnings` passes.
- [ ] `cargo test --locked` passes.
- [ ] `cargo build --release --locked` passes.
- [ ] Documentation / `docs/COMPATIBILITY.md` updated if applicable (distinguishing **Implemented** vs **Tested**).
