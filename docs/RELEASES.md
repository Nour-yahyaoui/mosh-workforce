# Releases

One tag per shipped state of the brain and the desk. The image is built from the tag by
`.github/workflows/container.yml`, so a release is a commit, a tag and notes — in that order.

| Tag | Date | What it was |
|---|---|---|
| `v0.4.0` | 2026-12-10 | A desk that works as a product: separate plan/build, a real workspace tree, a preview with a named allow-list, and a brain that names the model that answered |
| `v0.3.1` | 2026-12-06 | Version stamps and the tail of the pre-desk work |
| `v0.3.0` | 2026-12-06 | The command-first Rust-served workspace |
| `v0.2.0` | 2026-12-06 | Tool ecosystem, two agents, rebuilt landing page |
| `v0.0.1`, `v0.0.2` | 2026-12-06 | First build, then the web interface |

## Notes on a release

- The notes are the changelog. There is no `CHANGELOG.md`: the commit subjects carry the reason
  for each change, and a second file that restates them drifts from them.
- `v0.3.1` was tagged on a side branch rather than on `main`, so `git log v0.3.1..main` is not a
  useful history. Ask the API (`/compare/v0.3.1...main`) when the range matters.
- A release does not bump the version. `Cargo.toml` carries the version the code is at, and the
  tag names the commit that carries it.
