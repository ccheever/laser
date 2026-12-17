# Independent systems language trial 1

Freeze 2026-12-17. The existing reference is Laser 2173f85ce4707816e141062bb21251d0900de184.
This packet is the only reference material for the independent author.
The reference implementation has no authority over expected answers.
Build an executable challenger from scratch, alongside the reference.
Choose everything internal, including notation, units of composition,
types, ownership discipline, semantics, representation of control,
optimizer or lack of one, proof method, target path and artifact format.
No source or tool compatibility requirement. No reference code, IR,
verifier, compiler internals, translations, copied examples or design
documents. Standard tools are fine. Disclose every trusted dependency.
Freeze the challenger before a new author receives the transfer task.

## Requirements

* Make ordinary code readable and reusable. Give it an executable meaning,
  including order, finite loops, overflow policy, all exits and edits.
  Demonstrate abstraction across two uses. Refuse unresolved operations.
* Control the storage. Show where memory lives, element units, capacity,
  alignment, aliasing, lifetime, mutation rights, copies and total scratch.
  The caller lends buffers for one call. Reads can overlap reads. An edit
  is exclusive. Show where violations are detected and what the host owes.
  No allocator, system calls, unbounded stack or hidden interpreter in the
  timed functions. Darwin arm64, little endian, ordinary platform C ABI.
* Allow the author to take and release control at a chosen boundary.
  Show two different legal implementations of the same behavior. Demand
  actual layout, order, registers, flags, branches, instructions and bytes
  or diagnose an unsupported demand. Include vector control if possible.
  A change of schedule must leave the caller and contract intact.
* Run native code. Check what is actually linked. Distinguish exact identity,
  memory safety, correspondence to source and agreement on tested inputs.
  Challenge the checker with a changed value, destination, branch, clobber,
  return, edit order and stale evidence. Never run unvalidated mutations.
  Explain what could still go wrong. Localize a refusal for a fresh author.
* Keep verification cheap, builds fast and disk use small. Supply simple
  repeatable build, execution, inspection and negative test instructions.
  No task-specific builtins or recognizers. Missing capabilities score as
  gaps. Leave the current compiler, products and build system untouched.

## Public workloads

The harness may adapt ABI plumbing only. Each pointer is followed by an
unsigned 32-bit element count. All counts through UINT32_MAX are in scope
given real storage. Bases are naturally aligned, non-null even when empty.
The host supplies live initialized storage and exclusive edits. Return u64.

1. 'window(bytes, needle, pos)' borrows two byte buffers and a u32
   position. Return 2 if the entire needle would not fit at pos, even if
   the first byte differs. Otherwise return 1 on byte equality and 0 on
   inequality. Empty fits through the end inclusive. Include a dynamic,
   same-length mismatch and overlapping reads.
2. 'carry(defs, uses, incoming, after)' takes four u64 buffers. Only the
   last two are editable. Require equal counts divisible by four, else
   return 0 leaving both untouched. Start four independent u64 carries at
   zero. Visit rows of four words from last to first. For each lane let
   m = its carry AND (bitwise complement of defs[i]), write after[i] = m,
   then carry = m OR uses[i] and incoming[i] = carry. Return 1 including
   empty input. Dirty outputs are legal. This is a reverse dataflow step,
   with no graph edges. Try an exact choice inside this routine or for
   the entire function.

A third algorithm will test transfer under a frozen compiler. Expect a
different loop and data dependency, a failure with observable edits, and
a change of implementation. No advance access to its examples or answers.

## Lessons the requirements preserve

A dynamic operand once silently became empty. Two backends agreed on a
bad translation. A helper lost a bound the caller knew. A loop paid for
access but used a count as its next address. Two return points can have
identical types and different live state. Reading one's own output before
a store differs from reading after it. A legal flag-preserving instruction
can separate a comparison from its branch. A linked instruction can
disagree with the requested one. An unchanged leaf can hide validation,
allocation and conversion in the caller. Beating the original program
can still lose to an independently tuned one. Test those lessons without
assuming the previous remedies. Report unsupported cases honestly.
