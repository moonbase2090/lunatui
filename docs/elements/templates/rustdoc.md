# Rustdoc for an element type

The doc comment on the type is the first thing a reader sees in the API reference. Keep it short and let the element page carry the rest.

```rust,ignore
/// One line: what it is, as a noun phrase.
///
/// One paragraph: what it draws and what it does with the area it is given.
/// Name the theme tokens or styles it uses and the states it paints.
///
/// One paragraph: how it takes input and who keeps its state. Name the state
/// type and the method that turns an event into a result.
///
/// It reports the `Name` role, so an agent can find it by name and
/// `action`. See the element page in `docs/elements` for the full behavior.
pub struct Name { /* fields */ }
```

Each public method gets one sentence that says what it changes or returns, and its default when it is a builder. A builder says what the value does, not that it sets it. Name the type an argument is measured in, such as cells or bytes.

Do not link to repository paths from rustdoc: a link to a file does not resolve on the crate's documentation page. Name the element page in prose.
