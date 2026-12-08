# Live WebAssembly Playground Design

This document records the architecture, relationship to the existing quickstart sandbox, v1 scope, design decisions, open questions, live browser proof of concept, and v1 estimate for the interactive WebAssembly playground on `lunatui.com`.

## 1. Architecture and Relationship to the Quickstart Sandbox

The playground extends the existing `lunatui-web` WebAssembly crate and `xterm.js` host rather than duplicating them:

- **`site/quickstart.html` (existing quickstart sandbox):** Stays focused on the three onboarding templates (`minimal`, `list`, `form`) embedded in the quickstart flow.
- **`/playground` (new playground view, ON by default once visuals are approved):** Shares the same `lunatui-web` WASM binary (`site/assets/sandbox/lunatui_web_bg.wasm`), the same `scripts/build-web-sandbox.mjs` build, gzip-budget (400 KB), zero-bundled-fonts, and path-leak-scan pipeline, the same `xterm.js` terminal renderer and mobile input proxy, and the same static Cloudflare Pages deployment.
- **One additive WASM boundary:** Extend `lunatui_web::Session` with:
  ```rust
  pub fn set_params(&mut self, params_json: &str) -> Result<Vec<u8>, JsError>
  ```
  `set_params` validates and applies typed JSON parameter knobs directly to the running `App` and immediately returns the ANSI frame diff.

```text
/playground (Cloudflare Pages static assets)
  ├── Parameter knobs (example, cols, rows, theme, gap, wrap, density)
  ├── Synced copyable Rust snippet (derived from the same knob state)
  ├── Shareable URL hash (#example=grid&cols=80&rows=20&theme=dark)
  └── lunatui-web WASM Session (new / input / tick / resize / set_params)
        └── Real ANSI cell-grid diff -> xterm.js + mobile input proxy
```

## 2. V1 Scope (Prebuilt Live Examples + Parameter Knobs)

V1 runs 100% client-side in WebAssembly with real Lunatui output (no mocks, no server-side Rust compilation):

1. **Curated live widget and layout examples** (using shipped `0.1.49` layout features `GridLayout`, `Breakpoints`, and `flex-wrap`):
   - **Responsive layout (`grid`):** `GridLayout` + `Breakpoints` + `flex-wrap` dashboard; knobs: viewport columns (`40..120`), rows (`12..32`), gap, wrap toggle, theme (`dark`, `light`, `high-contrast`).
   - **Data and lists (`list` / `table`):** Interactive `List` and `DataTable`; knobs: row count, density, border style, theme.
   - **Forms and controls (`form`):** `Field`, `Choice`, `Button`, `Badge`, `Dialog`; knobs: theme, validation state, disabled toggle.
   - **Multi-pane (`split`):** `Card`, `Tabs`, and `Split`; knobs: split ratio, orientation, theme.
2. **Synced Rust snippet panel:** Displays the exact idiomatic Rust snippet matching the active example and current knob values, with one-click copy.
3. **Shareable URL hash:** Encodes example + knob values in the URL fragment (`#example=...&cols=...`), requiring zero server state.
4. **Site navigation and rollout:** Visual layout is reviewed before publishing on `lunatui.com`. Any separate "Try it" navigation entry links to `/playground` without coupling site navigation to this implementation.

## 3. Interaction Rules & Open Questions

### Viewport Fit vs. Dimension Knobs Disagreement
When the browser container's auto-fit size disagrees with the Columns / Rows dimension knobs:
- The playground has two explicit sizing modes: **Auto-fit** (default on load, driven by container width via `FitAddon`) and **Fixed dimensions** (entered automatically when the user adjusts the Columns or Rows slider, or when the URL hash specifies explicit `cols`/`rows`).
- In **Fixed dimensions** mode, `FitAddon` auto-resize is suspended and the terminal renders at the exact requested `(cols, rows)` inside a scrollable preview frame so narrow breakpoint testing (for example `cols=40` on a wide desktop display) and wide-grid testing (`cols=120` on a laptop) never fight window resize events.
- A visible **Reset to fit** control returns to **Auto-fit** mode and immediately re-fits to the container.

### App State Preservation Across Parameter Changes
- **In-place parameter changes (`Session::set_params` and `Session::resize`):** Live interactive app state **survives**. Active list/table selection, scroll offset, focused input field, typed form text, active tab index, and toggle states are preserved across theme, border-style, gap, wrap, density, and viewport resize changes. If a parameter shrinks a collection below the current selection (for example reducing `row_count`), the selection and scroll offset clamp cleanly to the last valid index.
- **Example switch (`template` change) or explicit `Reset`:** Constructs a fresh `Session` with clean default app state while retaining global presentation knobs (`theme`, and `cols`/`rows` if in Fixed dimensions mode).

### Remaining V1 Open Questions
1. **WASM gzip budget headroom:** Adding four parameterized examples to `lunatui-web` must stay within the 400 KB gzip budget enforced by `scripts/build-web-sandbox.mjs` (or adjust the documented budget explicitly if `DataTable` + `GridLayout` push near the cap).
2. **Phase 2 declarative layout editing:** If users want freeform layout editing later without server-side Rust compilation, a small client-side JSON/TOML layout interpreter compiled into `lunatui-web` can run at $0/month hosting cost.

## 4. Rejected Options

1. **Server-side Rust compilation in v1:** Rejected. Running `rustc`/`cargo` per user edit introduces 5–15s cold compile latency, sandbox/container operational overhead, and traffic-driven compute cost that risks exceeding the $20/month budget cap. Recorded as a future Phase 2 option only if spend is explicitly approved.
2. **Building a separate Canvas/DOM cell renderer from scratch:** Rejected. `lunatui-web` + `xterm.js` + the mobile input proxy already renders real Lunatui ANSI frames with keyboard, pointer, IME, and mobile support and passes path-leak scanning.
3. **Duplicating `site/quickstart.html`:** Rejected. Both views share one WASM bundle and terminal host.

## 5. Live Browser Proof of Concept

A runnable browser prototype lives in `scripts/site/playground-poc.html` with an automated Chromium verification script in `scripts/site/verify-playground-poc.mjs`. It loads the shipped `site/assets/sandbox/lunatui_web_bg.wasm` and `xterm.js` directly (real Lunatui WASM output, no mocks) with interactive Example, Columns, Rows, Down, Enter, and Reset controls plus a synchronized Rust snippet.

### Reproduction Steps
From the repository root (with `site/node_modules` installed):

```sh
node scripts/site/verify-playground-poc.mjs
```

### Verified Chromium Receipt
```text
Page errors: 0
Initial (list 80x20): frames=1 bytes=2844 running=true | selection: "> Gauge"
After Down key:       frames=2 bytes=266  running=true | selection: "> Table"
After Resize (56x20): frames=3 bytes=2268 running=true | selection: "> Table" (preserved) | snippet: Session::new("list", 56, 20)
After Switch (form):  frames=4 bytes=2405 running=true | rendered:  "Name *  Ada"        | snippet: Session::new("form", 56, 20)
```

## 6. V1 Estimate and Hosting

| Workstream | Scope | Estimate |
|---|---|---|
| `lunatui-web` parameterized examples | `Session::set_params(json)` + 4 curated examples (`grid`, `list`/`table`, `form`, `split`), unit tests, gzip/leak-scan check | 2 days |
| `/playground` page and controls | Static Cloudflare Pages view reusing `xterm.js` + mobile proxy, Auto-fit / Fixed sizing toggle, knob panel, synced Rust snippet + copy, URL-hash sharing | 2 days |
| Browser E2E and verification | Playwright desktop + mobile specs, `scripts/build-web-sandbox.mjs` check | 1 day |
| **Total V1** | **~5 engineering days (~1 sprint)** | **$0/month incremental hosting** |

Hosting assumes static assets served from the existing Cloudflare Pages site (unlimited static requests on Pages) with prebuilt WASM assets produced in the existing release/CI pipeline and zero server-side compilation spend (well within the $20/month budget cap).
