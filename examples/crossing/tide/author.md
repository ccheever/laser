# Author report

`python3 -B tide.py build plain.src -o probe.o` succeeded (exit 0, no diagnostics).
`python3 -B tide.py inspect plain.src --only braid` reported zero local stack
and zero caller argument area. Its loop carries a in x2 and b in x3.
The source leaves both seeds unchanged, checks w before updating either local
or storing, and uses the documented wrapping arithmetic. No native code ran;
this is compilation and inspection evidence, not runtime validation.

The README and example sources provide no local register residency syntax.
I tried local annotations as explicit placement requests, keeping the same
algorithm. These annotations are experimental requests, not documented Tide.
Each was compiled with `python3 -B tide.py build FILE -o probe.o`:

```text
tide: placed.src:5: braid: unsupported AnnAssign
tide: swapped.src:5: braid: unsupported AnnAssign
tide: conflict.src:5: braid: unsupported AnnAssign
```

All three builds exited 1; their rejected sources are preserved. `swapped.src`
changes only the two register annotations relative to `placed.src`.
`conflict.src` requests both live values in x9, but rejection occurs at the
first annotation: this is not an allocator interference diagnostic.

As a user, the ordinary loop was straightforward. I could not express or
validate the requested two-value residency using the documented public
language. Block instruction replacements constrain instructions and preserve
boundary register state; they do not document a way to reassign loop-carried
locals globally. A hard local residency declaration, support for exchanging
assignments, and an overlapping-live-values conflict diagnostic are missing
from the public interface I was given. No placement or performance claim is
established. Only probe.o was removed; preexisting files were left unchanged.
