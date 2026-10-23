# Change request

You are changing the subscription client in ./subscription (client.lsr, tests.lsr). The program is in production; keep every existing test passing and add tests for the acceptance examples.

## T3 — schema evolution: row versions

**Request.** Rows gain an optional version. The protocol line becomes
`row=KEY` or `row=KEY;v=N` (N a non-negative integer). A row carries
`version: Option<i53>`, `None`/absent for the
old form. A line `row=KEY;v=` or `row=KEY;v=x` is a decode failure. All
existing tests must keep passing unchanged. **Acceptance.** (a)
`"seq=1\nrow=a;v=3\nrow=b\n"` delivers rows `[(a, Some 3), (b, None)]`; (b)
`"seq=1\nrow=a;v=x\n"` is ignored as a decode failure; (c) a listener that
prints each row's version prints `3` then `-` for the rows in (a).
