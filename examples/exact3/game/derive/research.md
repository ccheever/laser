# Derive experiment

## Look deadlines

On the pinned release macro, the two argument orders, either absent end,
zero, the full-width maximum and an untracked look match the K reduction.
The initial replay rejects changing the comparison to choose the earlier end.
Track computes the optional ends outside the reducer, as in the original.
The reducer retains one u64 and borrows input slices without allocation.
This slice alone tells us nothing about field classification or list identity.
On this host the default ld64.lld rejected arm64e.x1 SDK stubs. Selecting
the active Apple linker lets both native test arms run.

## Field tables

The first usable table is Identity from sim/types.rs. K computes its
23-byte shape and round-trips its 16-byte body on all three builds.
That self-check alone cannot establish the byte order. The next comparison
uses independent Rust derives and invalid inputs. Parent indices let the
same six scalars describe an array, option, nested record or enum. Shape
construction scans siblings quadratically. Reads and writes borrow a
528-word local stack and publish caller storage only on success.

The vendored graph and value modules are unchanged generated files from
game/data/shared. The 1,578-line generated shapes module is exempt from
the repository source cap. types and digest come from game/data, UTF-8
validation from base snapshot 007. assemble.py takes only the two UTF-8
functions and joins the digest with its private types. The graph and value
modules share types by native sibling imports. No Rust input builds K.

## Generated value comparison

The original derive builds Identity, Packet, Scalars and Prior. The
independent K declarations must reproduce the entire wire shape before
reading any input. Each vector checks decode and skip errors, refusal
details, position and canonical re-encoding. The release native comparison
adds a million inputs, including all low variant bytes, corrupt lengths,
non-UTF-8, float payloads and trailing data. This is a sample, not proof
for custom field implementations. The replay checks four schema changes
against the actual Rust cursor. The generic game/data evolving reader
refuses a retired field even after schema comparison accepts it. The local
gdr_walk in evolve.lsrk adapts that K loop and skips those fields by their
saved shape. No vendored source changed. The accompanying ordered plan
check refuses changes to unplanned enum variants. More complex interacting
changes and per-type constructors need separate evidence.
