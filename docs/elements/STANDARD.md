# Element documentation standard

Every public Lunatui element has one page in this folder. An element is a widget or component a program draws and drives: `Button`, `TextInput`, `Tabs`, and the rest. This standard says what a page contains, in what order, and how a claim on it is kept honest. Start from [`templates/element.md`](templates/element.md).

The rustdoc on the type stays the reference for each method. The element page is for the person choosing and wiring the element: when to use it, what it needs, how it behaves, how a person and an agent drive it. It does not repeat method docs line for line; it indexes them and adds what rustdoc cannot show across types.

## Rules

1. **One page per element family.** The file is the type's name in kebab case: `button.md`, `text-input.md`. When two crates ship the same name, each gets its own page and each page links the other under Related; its "When to use" says which to pick. A small companion type (a state type, a drag helper, a toggle) is documented on the page of the element it serves.
2. **Fixed sections, in this order, with these exact headings.** A checker enforces them (see Check).
3. **Every claim is backed.** A statement about behavior is true of the code at the "Checked at" version and is tied to a test or to a line a reader can find. A row in Limits and edge cases names its test; a row with no test says `no test yet`, which is a gap to close, not a hidden one.
4. **Complete.** Every `pub fn` in the Source files of the Facts table appears in backticks on the page. A public method with no mention fails the check. When a source file holds several elements, the Source row follows the path with the type names in backticks, such as `` `lunatui-widgets/src/input_state.rs` (`TabsState`) ``, and the check reads only that type's impl blocks.
5. **Plain terms.** Say what the element does in the order a person meets it. Use the names in the code. Say "cell", "row", "area" as the rest of the docs do. No marketing words, and no "simply" or "just".
6. **Examples compile.** A Rust snippet uses only API listed on the page and is checked by pasting it into a throwaway test before the PR. The PR proof says so. Mark each snippet `rust,ignore` because the page is not built by cargo.
7. **Agents are first-class.** The Named control and agent section is never skipped. If the element has no agent action, it says so and says what an application does instead.

## Sections

| Heading | What goes in it |
|---|---|
| `# <Name>` and one summary line | One sentence a person can match against what they need. |
| `## Facts` | The Facts table below. |
| `## When to use` | What the element is for, and what to use instead for nearby needs, with links to their pages when they exist. |
| `## Quick start` | The shortest snippet that draws the element and handles its input. |
| `## Construction` | A table of builder methods: `Method`, `Default`, `Effect`. Include `new`. |
| `## Appearance and states` | What each variant and state looks like, with the tokens or styles used. Say which states the element paints itself and which the app sets. |
| `## Layout` | How it measures, what it does when the area is too small, empty or wide. |
| `## Input and state` | Which events move it, who owns the state, the state type's methods, and what the app must do each frame. |
| `## Named control and agent` | The role, the actions it takes, how it is registered, what request an agent's action becomes and how the app applies it, and the refusals. |
| `## Limits and edge cases` | A table of `Case`, `What happens`, `Test`. |
| `## Related` | Links to neighbouring pages, ADRs and guides. |
| `## Verified by` | A list of `path::test_name`, one per line, in backticks. These are the tests that make the page's claims true. |

## Facts table

The first table on the page, under `## Facts`, with these rows in this order. A row that does not apply says `none`.

| Row | Content |
|---|---|
| Type | The public type or types with their crate path. |
| Crate | The crate that owns it. |
| Feature | The Cargo feature that enables it, or `always on`. |
| Source | Repository paths of the source files, in backticks. The completeness check reads these. |
| Role | The `AccessibilityRole` it reports, or `none`. |
| Agent actions | The `ActionKind` values its role takes, or `none`. |
| State | The state type the app keeps for it, or `none`. |
| Checked at | The workspace version the page was last checked against. |

## Check

Run `cargo xtask check` to see element-page warnings alongside the repository checks. The dedicated element-docs CI job runs the strict checks below.

```sh
python3 scripts/check-element-docs.py
python3 scripts/check-element-docs.py --self-test
```

The first command checks every page in this folder: the section headings and their order, the Facts rows, that each `Source` path exists, that every `pub fn` in each source appears in backticks, that every `Verified by` test and every test named in a Limits row exists as a `fn` in its file, and that every repository path written in backticks exists, every relative link resolves, and the page names no ticket. It also fails when a public type of `lunatui-widgets` that implements `Widget` or `StatefulWidget` is not named in the Type row of any page, so a new widget cannot land without one. `NamedControl` is exempt; the list is `EXEMPT` in the script, and an entry that is no longer a public widget fails too. The second corrupts a copy of a real page in eleven ways (a deleted section, swapped sections, a missing Facts row, an undocumented method, an undocumented state method, a missing test, a bad Source path, no Source, a Limits row with no test and no `no test yet` mark, a ticket name and a dead link), drops a widget's page from the set and adds a stale exemption, and fails unless the checker rejects each one.

The site lists every page on `site/elements.html`, generated from the title, the summary line and the Crate, Feature and Agent actions rows of each page. After adding or editing a page, run `python3 scripts/build-site-elements.py` and commit the result; the first command above fails when the file is out of date, and `--self-test` proves a new page is caught.

The checker does not run the tests it names and does not compile snippets. The author runs the named tests, and the reviewer reruns them at the head.

## Reviewing a page

A reviewer reads the page against the code and checks:

- Each default in Construction matches `new`.
- Each state described in Appearance and states is drawn that way. Render it, or find the test that does.
- The Named control section matches `ActionKind::for_role` for the role and the test that drives an agent through it.
- No behavior is claimed that no test or code shows. A claim without a test goes in Limits as `no test yet`.
- The page does not name a ticket, a seat, a tool or a person.

## Adding an element

1. Copy `templates/element.md` to `<name>.md` and fill every section.
2. Add the element to the index in [`README.md`](README.md).
3. Run the checker. Fix what it names.
4. In the PR, say which tests you ran and that the snippets compile.
5. When the element's behavior changes in a later PR, that PR updates its page and "Checked at" in the same change.
