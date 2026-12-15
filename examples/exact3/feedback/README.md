# Compiler feedback from the Exact3 port

This directory is the port's report to the Laser K compiler: what the
language and compiler stopped lanes from writing, and what gave a wrong
result.

- [`COMPILER-REQUESTS.md`](COMPILER-REQUESTS.md): 43 items, each
  reproduced on compiler commits af0e038d and dc92ac9b, classified
  (soundness, missing capability, diagnostic, not a compiler limit) and
  ranked by the number of lanes it stopped. Seven are soundness
  defects: a program is accepted and its result is silently wrong.
- [`workarounds.md`](workarounds.md): the K form that gets round each
  limit today, with a snippet that compiles. Every lane has a copy.
- `repro/`: one standalone file or small directory for each item, named
  by item number.

[observed] `repro/08-keyword-field-hang.lsrk.txt` makes `laser check`
grow without bound: 99 GB of memory in 68 seconds on the machine that
reduced it. It carries a `.txt` suffix so that nothing compiles it by
accident. Copy it to a `.lsrk` name and run it under a memory limit.

Each lane also keeps a `## Friction` section in its own report: the K
it wrote and the K it wished it could write. The request list is
rebuilt from those reports as the port proceeds.
