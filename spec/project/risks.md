# Risks and spikes

The risks named for 0.1.0 and how each was to be settled.

| Risk | Spike | Exit criterion |
| --- | --- | --- |
| libghostty-vt C ABI may not expose per-frame dirty cells | Build `femux-vt` first, benchmark diff extraction on a 200×60 grid under `yes` | ≤ 2 ms per frame on a laptop |
| `termwiz` Kitty graphics placement API gaps | Render one image at a pane offset in a throwaway client | Image clipped correctly on resize |
| macOS fg process wait-state detection | Prototype tier 2 on macOS with Claude Code | Blocked state detected within 2 s, else document hook-only on macOS |
| Zig toolchain friction for contributors | Document install in `CONTRIBUTING.md`; cache in CI | Fresh clone builds in one documented command |
