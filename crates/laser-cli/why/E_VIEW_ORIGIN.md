A returned view does not derive solely from its declared backing parameter.

An `@p` result may follow storage owned by `p`; it may not cross an object handle or borrow a local or another parameter. Return an index and let the caller slice, or copy when a single origin is insufficient.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#1-zero-copy-apis-a-view-result-with-exactly-one-origin).

Failing program:

```laser
fn first(a: bytes, b: bytes) -> []u8 @a { b.view() }
```

Fixed program:

```laser
fn first(a: bytes, b: bytes) -> []u8 @a { a.view() }
```

Related: `E_VIEW_STORED`, `E_VIEW_ACROSS_AWAIT`.
