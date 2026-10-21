# Portable data module

Run `cargo build --workspace`, then `./target/debug/laser test examples/data_module`
(six deterministic tests) or `./target/debug/laser run examples/data_module`
(a local Article printed as compact JSON). Structured run records are available
with `--records <path>`.

`answer` fetches through a client narrowed to `https://api.realworld.show` and
requires lexical `provide … as net`. `Store.api_path` selects the path prefix;
tests use `/api`. The fake returns a direct Article for `article` and an array
of Articles for `articles`. `parse(source, body)` is the explicit JSON ingress
for those two shapes; this slice does not adapt the live RealWorld service's
response envelopes or implement secret storage.

Article keeps the portable object form from the worked example. Each decode
allocates a fresh object; the JSON boundary preserves fields, not identity.
`answer` takes `own args: List<Value>` because v0 conservatively rejects a
borrowed list across `await`. Its return type, effects, and `uses net` match
the seam in the lane brief. The runnable main uses local data because Pilot's
host HTTP adapter currently reports `NetError.Failed`; the tests cover the
network seam with `Caps.fake()` and scripted responses.
