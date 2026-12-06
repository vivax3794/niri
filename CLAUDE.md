# CLAUDE.md

Personal fork of niri (upstream: https://github.com/niri-wm/niri, remote `upstream`; fork: `origin`).
The fork's additions are AI-written and not reviewed by the owner. The warning at the top of `README.md` says so and must stay there.

## Workflow

- VCS is jj. Fork changes sit as a small stack on top of `main@origin`. Rebase with `jj git fetch --remote upstream && jj rebase -d main@upstream`.
- Build, test and lint inside the flake dev shell: `nix develop --command cargo test --lib layout::tests::fork`, `nix develop --command cargo clippy --all-targets`.
- The `egl_*` tests fail without a GPU renderer. They fail on upstream too.
- The fork is consumed by `/etc/nixos` through niri-flake's `niri-unstable` input.

## Features and decisions

Every addition sits behind a config option and is off by default, so it could still go upstream.

### `layout { anchor-right-on-shrink }`
- Applies when the active column's right edge (plus gap) was at or past the working area's right edge before it shrank. Not limited to the last column.
- Only for non-interactive width changes of normal (not fullscreen/maximized) columns, and not in always-centered mode.
- The view never scrolls left past the first column.
- Code: `ScrollingSpace::right_anchored_view_offset`, called from `update_window`.

### Filler columns
- Marked by the window rule `filler true` or the action `toggle-column-filler` (column-level override, `Column::filler_override`).
- Triggered when a column is activated and when the active column's width changes (`update_window`).
- Only fillers directly next to the active column resize. A focused filler keeps its width.
- Width = working area width − active column's target width − gaps. Two fillers split the space evenly.
- The active column's target width (`Column::target_width`) is used, not its committed width, so a newly opened window doesn't trigger a resize from its pre-configure size.
- Skipped when the result is below the filler's min width, for non-normal sizing modes, for tabbed columns with more than one window, and in always-centered mode.
- Exposed over IPC as `WindowLayout::is_filler`.
- Window-rule matcher `is-filler`, fed by `LayoutElement::set_filler` from `ScrollingSpace::refresh` (always `false` for floating windows). Rules that use it have their `filler` property ignored, to avoid a recompute cycle.
- Tests: `src/layout/tests/fork.rs`.
