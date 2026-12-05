# lunatui-data-table

Data table for lunatui. A [`DataTable`] wraps the core `Table` and `Scrollbar` in a rounded,
bordered frame with a muted bold header, striped rows and an accent cursor row. Rows come from
any `RowSource`, so only the visible rows are read; a scrollbar sits on the right edge when the
rows overflow. Pass a `TableState` for cursor movement, range selection and sorting, and the
table shows the state's sorted view. All colors come from `lunatui-ui-tokens`.

![Sorting services, filtering the release log and changing months in Graphite mode](../docs/media/graphite-data-views.gif)

Run `cargo run -p lunatui --example graphite_data_views` to try it. Use Up and Down to select a service, `s` to sort, and `[` or `]` to scroll the table. The log uses `j` and `k` to scroll, `f` for follow, and `/` to edit its filter. Page Up and Page Down change the month.
