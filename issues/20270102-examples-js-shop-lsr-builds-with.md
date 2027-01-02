# `examples/js/shop.lsr` builds with `--wasm` and can't be checked

**Status:** Open
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2027-01-02

Its `extern fn seen` has the name of a function in our own C. `build --wasm` takes it,
and everything else refuses it, with a clear message:

```
$ python3 -B r/laser.py check r/examples/js/shop.lsr
shop.lsr:22: what S makes has a seen of its own, so this one needs another name. …
```

So whoever changes this example can't ask about it. Another name in `shop.lsr` and
`main.mjs` is enough for the example. Better would be that our own C has names that
nobody else would take. Found on 2027-01-01 with the compiler of `236cafce2c`.
