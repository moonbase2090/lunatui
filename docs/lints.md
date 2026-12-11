# Lints and lint expectations

This file has three lists, kept current in every PR:

- **Lint rules (PRD M15):** a mistake found more than once during development (review findings, CI failures, bugs) becomes a lint rule in the same PR or the next one.
- **Lint expectations (PRD M16):** `#[allow]` is not permitted. The only suppression is `#[expect(lint, reason = "...")]`, and every one in the codebase is listed here. `cargo xtask check` fails on an unlisted `#[expect]`, one without a reason, or a listing whose `#[expect]` no longer exists.
- **Checks:** what enforces M14 and M16 mechanically.

Changes to this file need MB2090 sign-off (`.github/CODEOWNERS`).

## Lint rules (M15)

| Rule | Enforced by | Mistake it prevents | Added in |
|---|---|---|---|
| Package links | `Links` workflow (`moonbase2090/.github/actions/package-links`, pinned by SHA) | A `docs.rs/<crate>` or `crates.io/crates/<crate>` link (in `site/`, Markdown, docs or rustdoc comments) to a crate that isn't published on crates.io; the registry is queried at CI time, and crates with `publish = false` fail without a query. Mark a deliberate line with `package-links: ignore` | Dead docs.rs links fixed in #277 |
| Dead links | `Links` workflow (lychee, pinned) | External `http(s)` links in Markdown and `site/` that no longer resolve. Retries 4 times; 403/429 count as alive; loopback and private hosts are skipped | Dead docs.rs links fixed in #277 |

## Lint expectations (M16)

| Location | Lint | Reason | Added in |
|---|---|---|---|
| `benches/src/calibration.rs`, `grow_buffer` | `clippy::same_item_push` | Growing one push at a time is the workload being measured | PR 02 (#4) |
| `benches/benches/gungraun_calibration.rs`, crate root | `missing_docs` | gungraun's benchmark macros generate undocumented public items | PR 02 (#4); `#[allow]` replaced in #6 |
| `lunatui-term/src/bin/session_pty_probe.rs`, `run_panic` | `clippy::panic` | PTY integration test exercises panic restore | PR 10 (#22) |
| `lunatui-image/src/vector.rs`, `fixed` | `clippy::cast_possible_truncation` | Round pixel coordinates for the vector wire format | Native vector charts |
| `apps/tokens/src/presentation.rs`, `retarget` | `clippy::cast_precision_loss` | Convert model totals to proportional bar widths | Tokens dashboard |
| `apps/tokens/src/presentation.rs`, `frame` | `clippy::cast_possible_truncation` | Narrow the bounded gradient phase to f32 | Tokens dashboard |
| `apps/tokens/src/screen.rs`, `rounded_count` | `clippy::cast_possible_truncation` | Round the animated value to a whole displayed token count | Tokens dashboard |
| `apps/tokens/src/screen.rs`, `rounded_count` | `clippy::cast_sign_loss` | Display a nonnegative token count | Tokens dashboard |
| `apps/tokens/src/session.rs`, `burn_per_minute` | `clippy::cast_precision_loss` | Convert the cumulative token difference to a display rate | Tokens dashboard |

| `lunatui-look/src/cast.rs`, `index`, `count`, `single` | `clippy::cast_possible_truncation` | Turn a non-negative chart position or cell count into an index, or narrow a unit fraction to f32 to pick a colour | Look painters |
| `lunatui-look/src/cast.rs`, `index`, `count` | `clippy::cast_sign_loss` | The value is clamped at zero before the cast, so it cannot wrap | Look painters |
| `lunatui-look/src/cast.rs`, `wide` | `clippy::cast_precision_loss` | A sample position far below 2^52 becomes f64 exactly | Look painters |
| `lunatui-widgets/src/pie_chart/pixel.rs`, `scalar` | `clippy::cast_possible_truncation` | Convert finite, bounded chart coordinates to tiny-skia's f32 coordinates | Pixel PieChart |
| `examples/widget_preview.rs`, `pie_scene` module | `dead_code` | The cell preview uses only Cells; the shared scene's Hidden and Native variants are used by the live comparison example | Native pie legends (#276) |
| `lunatui-widgets/src/chart/pixel.rs`, `scalar` | `clippy::cast_possible_truncation` | Convert finite, clipped chart coordinates bounded to 4096 pixels to tiny-skia's f32 coordinates | Pixel Chart |
| `lunatui-widgets/src/canvas/pixel.rs`, `scalar` | `clippy::cast_possible_truncation` | Convert finite, bounded canvas coordinates and extents to tiny-skia's f32 coordinates | Pixel Canvas |
| `benches/src/widget_suite.rs`, `picker_cell` | `clippy::cast_possible_truncation` | Turn a rounded unit fraction of a few cells into a cell index for the ratatui twin | ColorPicker |
| `benches/src/widget_suite.rs`, `picker_cell` | `clippy::cast_sign_loss` | The fraction is clamped at zero first, so the cast cannot wrap | ColorPicker |
| `lunatui-widgets/src/color_picker.rs`, `round_index`, `round_degrees`, `percent`, `hsv_to_rgb` | `clippy::cast_possible_truncation` | Turn a rounded and clamped unit fraction into a cell index, degree, percent or color byte | ColorPicker |
| `lunatui-widgets/src/color_picker.rs`, `round_index`, `round_degrees`, `percent`, `hsv_to_rgb` | `clippy::cast_sign_loss` | The value is clamped at zero before the cast, so it cannot wrap | ColorPicker |
| `lunatui-widgets/src/graphite/text.rs`, `round` | `clippy::cast_possible_truncation` | Round a finite glyph position, far inside the `i64` range, to a whole pixel; the cast saturates | Graphite text |
| `lunatui-widgets/src/graphite/outline.rs`, `whole` | `clippy::cast_possible_truncation` | Truncate a finite glyph bound or scaled coverage value, far inside the `i32` range, to a whole number; the cast saturates | Graphite text |
| `lunatui-badge/src/graphite.rs`, `whole` | `clippy::cast_possible_truncation` | Round a finite pixel length, clamped to 0 to 4096, up to whole pixels | Graphite badges and keycaps |
| `lunatui-badge/src/graphite.rs`, `whole` | `clippy::cast_sign_loss` | The length is clamped at zero before the cast, so it cannot wrap | Graphite badges and keycaps |
| `lunatui-widgets/src/graphite_ui.rs`, `whole` | `clippy::cast_possible_truncation` | Round a finite pixel length, clamped to 0 to 4096, up to whole pixels | Graphite tabs, accordion and block |
| `lunatui-widgets/src/graphite_ui.rs`, `whole` | `clippy::cast_sign_loss` | The length is clamped at zero before the cast, so it cannot wrap | Graphite tabs, accordion and block |
| `lunatui-prismattyc/src/client/backing.rs`, `PreparedImage::prepare_cancellable` | `clippy::too_many_lines` | Platform backing creation, pixel initialization, and validation stay ordered before descriptor admission | Native image presentation |
| `lunatui-prismattyc/src/client/control.rs`, `Control::step_inner` | `clippy::too_many_lines` | One control step validates sequence, opcode, size, and descriptor ownership before returning a record | Native image presentation |
| `lunatui-prismattyc/src/client/control.rs`, `receive` | `clippy::too_many_lines` | Ancillary descriptors are validated in one ordered pass before they are returned | Native image presentation |
| `lunatui-prismattyc/src/native.rs`, `drain` | `clippy::too_many_lines` | Discovery preserves incomplete and unrelated terminal input while draining the ordered stream | Native image presentation |
| `lunatui-runtime/src/run.rs`, `run` | `clippy::too_many_lines` | The terminal event loop keeps frame rendering, input, and native image lifecycle ordered in one loop | Native image presentation |

## Checks

| Check | Enforced by | What it rejects |
|---|---|---|
| Workspace lints | `[workspace.lints]` in `Cargo.toml`, clippy with `-D warnings` | `missing_docs`, `unsafe_op_in_unsafe_fn`, clippy `pedantic`, and the restriction lints `allow_attributes`, `allow_attributes_without_reason`, `undocumented_unsafe_blocks`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented` |
| Comments (M14) | `cargo xtask check` | Any comment except the fixed license header, `// SAFETY:` runs directly before `unsafe`, and `///` docs. Also `//!` and every block comment |
| Doc placement (M14) | `cargo xtask check` | `///` on anything but `pub` items, and crate docs other than `include_str!` of a README |
| Error types (API review) | `cargo xtask check` | A `pub` type named `*Error` in a library crate's `src/` without `#[non_exhaustive]` |
| Expectations (M16) | `cargo xtask check` | Unlisted, unreasoned or stale `#[expect]` |
| Member manifests (M16) | `cargo xtask check` | A member without `[lints] workspace = true`, or with its own `[lints.*]` table |
| Dependency allowlist (M16) | `cargo deny` (`[bans] allow` in `deny.toml`) | Any crate not on the allowlist, including transitive and platform-specific crates |
| Sign-off (M16) | `cargo xtask signoff` in the Sign-off workflow, plus CODEOWNERS review | A change to a path in `.github/CODEOWNERS` without the `mb2090-signoff` label |
| Frame budget (PRD §1.3) | `cargo xtask bench` (ceiling bench) | Any worst-case frame sample over 16 ms on the CI runner |
