# Relation — values and bounded relationships

A small native language experiment for this local Arm64 Mac. Requires installed
Python 3, Clang and the macOS linker; no packages or setup. Programs are compiled,
never interpreted. Read [LANGUAGE.md](LANGUAGE.md) to write new programs and
[RESULTS.md](RESULTS.md) for evidence, performance and limitations.

```sh
python3 -B test.py
python3 -B build.py public.src /tmp/relation.o
clang -O3 your_driver.c /tmp/relation.o -o /tmp/your_program
python3 -B check.py public.src /tmp/your_program
/tmp/your_program
```

Use absolute paths for outputs as shown. Input/output paths may be elsewhere;
run these commands from this directory or use absolute script paths. Keep the
executable unstripped, with every source function retained. Check before running.
The checker does not execute its input. `test.py` builds in a temporary directory,
checks linked code, runs native randomized tests, and rejects corrupted files
without executing them. It needs no Rust. Optional `python3 -B bench.py` compares
against installed Rust, including an explicit NEON baseline.

Start with this complete program in `sum.src`:

```python
def sum_words(data: read64) -> u64:
    total = 0
    for i in range(0, len(data)):
        total = total + data[i]
    return total
```

Compile it using the same `build.py` command. A complete C driver is:

```c
#include <stdint.h>
extern uint64_t sum_words(const uint64_t *, uint32_t);
int main(void) {
    uint64_t words[] = {10, 20, 30};
    return sum_words(words, 3) == 60 ? 0 : 1;
}
```

Every function is a public C symbol. Scalar arguments and all returns are
`uint64_t`. Each buffer becomes a pointer followed by `uint32_t` count, in source
argument order. `read32`/`edit32` use `uint32_t` elements; `read64`/`edit64` use
`uint64_t`. Read pointers are const. Counts may be zero. Hosts promise live,
initialized, non-null, naturally aligned storage and that each edit buffer is
disjoint from every other argument. Read buffers may overlap. These promises are
not checked at the C boundary.

`public.src` implements carry, unfold, compose and solve exactly as specified in
`brief.md`. `compose` makes actual calls. `bad.src` must fail compilation because
it lends the same edit twice. `examples.src` demonstrates reduction, composition,
disjoint subviews, partial failure, dynamic subviews, SIMD alternatives and
instruction controls. All exit paths recover the caller's access because lends
cannot escape a synchronous call. Failure retains earlier edits.

The checker establishes correspondence to a fresh compilation and checks linked
call destinations. It is **not an independent semantic or memory-safety proof**.
Compiler and Clang correctness, the host contract and executable loading remain
trusted. Do not treat its success message as a safety certificate.
