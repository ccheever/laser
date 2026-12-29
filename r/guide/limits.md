# Calls and limits

Run these commands at the repository root. The [journal](../examples/storage/journal.lsrr) has one client, `replace`. Its caller chooses a function to handle each operation. The [file version](../examples/storage/disk.lsrr) calls C. The replay version passes the state through a plain S model.

```sh
python3 -B r/laser.py effects r/examples/storage/disk.lsrr live replay
```

Look for `live -> replace[host] -> host -> extern file_step`. Replay takes a different path through `replace[model]`. With no names, the report includes private functions too.

The report uses the [ships](machine.md#what-ships) reader on a single C translation unit, before LLVM optimization. Each walk starts inside the S body, after any public argument checks. It shows one shortest path per boundary, including allocation introduced by lowering. A path may be dead. The walk ends at a failed check, an unknown call, or a foreign or raw function. That function can do anything. Creating a device model is a source assumption. “No boundary seen” says nothing about termination, mutation, timing or permissions.

The last lines compare the graph with the undefined symbols of an optimized native **inspection object**. That object retains private functions even if you selected only one entry. A new symbol such as `memcpy` can appear during optimization. This comparison cannot say which entry uses it, which implementation the linker picks, or what that implementation does. Handwritten instructions skip this host comparison.

## Require a limit when building

```sh
python3 -B r/laser.py build r/examples/storage/disk.lsrr --no-extern replay -o /tmp/disk.o
python3 -B r/laser.py build r/examples/storage/journal.lsrr --allow none -o /tmp/journal.o
```

* **`--no-extern NAME`** applies the existing `ships no extern` call check to a public entry. Repeat it for several entries. A missing name or an unreadable graph fails the build. The check still applies if someone removes the local promise. Replacing `replay` with `live` above fails and names the path. Other entries can use foreign functions. An object leaves those for its caller to link. A shared library includes the usual C companions. Allocation, system randomness and runtime calls are separate concerns.
* **`--allow none`** checks the whole S input, even unused declarations in imported files. It refuses foreign declarations, raw functions and devices, assembly, `secret()`, `unique()` and generated uses of their entropy helpers. It accepts only `.lsrr` input and refuses neighboring C companions. Write the output in a separate directory to avoid confusion with a companion. The compiler and runtime can still allocate, copy, report failure or call the system.

Choose one of the two. Both use a fresh single unit, default native compilation, ordinary checks and one output ending in `.c`, `.o`, `.so` or `.dylib`. They exclude handwritten instructions, custom compiler flags, special targets, parallel S execution and alternate fast bodies. Generated C still needs its final compilation and link. These checks trust the build environment and runtime. An OS must enforce authority over actual resources.

## Check the linked timer

```sh
python3 -B r/laser.py build one/raw/kernel.lsrr --target arm64-bare -o /tmp/clock.elf
python3 -B one/raw/verify.py /tmp/clock.elf --stack 608
python3 -B one/raw/verify.py /tmp/clock.elf --entry f_interrupted --stack 96
```

The [second reader](../../one/raw/verify.py) expects the example’s unstripped, static AArch64 ELF and LLVM-style `objdump`. It checks executable words for the QEMU virt board, including the vector, register saves, public checks, handler, timer programming before acknowledgement, and return. A new compiler may produce a valid sequence it refuses. Read the changed instructions before changing the accepted profile.

The first budget includes the deepest foreground stack pointer displacement plus one interrupt. The wrapper releases its 16 bytes before jumping to the 96-byte body. With the entry’s 192 bytes, the interrupt adds 288. The last command checks **only** displacement below the named entry. Both checks assume trusted assembly tools, ordinary calls and returns, in-frame accesses and valid memory mappings. The board profile also assumes a live aligned Clock disjoint from the handler's stack and devices, a single writer, and no nesting or faults. The foreground passes the Clock to `silence` before its storage expires. A stack budget cannot establish those assumptions, total memory use, termination or device behavior.

Run `python3 -B r/tests/board.py` with the intended Clang first on PATH and `python3 -B r/tests/raw.py` for the model and board checks. Install `qemu-system-aarch64` to include boot tests.
