# Dynamic palettes and Material

See the [public interface](../README.md) for role keys and palette access.
The session lends light and dark palette storage, ancestor chains, material
rows and paint channels. K owns palette admission, the refresh decision,
role mapping, alpha, contrast, surface selection, material fallback and
the invalidations produced from changes. The session publishes accepted
theme changes and clears retained dependencies on replacement.

## Loans and results

The palette contains twelve light and twelve dark ARGB words. The
session supplies the previous palette and whether roots exist. K
refuses a length other than 24, distinguishes an unchanged palette
from the first accepted palette and requests a refresh when required.
The error text in the public Rust result belongs to the adapter.

An ancestor chain is a leaf-first sequence of scheme, accent mode,
light RGBA and dark RGBA. The session bounds ascent using the same
MAX_SCENE_DEPTH as the reference. K stops at the nearest explicit
scheme or accent override. Auto accent ends its own search. A scope
change returns a mask for the scheme walk, accent walk, deletion or
replacement of the cached entry. Visit results independently request
marking a node visited, publishing it and expanding its children.
K stores the sent keys, root set and visited set. The session lends
the pending traversal stack, snapshot and reverse index from ancestors
to text nodes. The role action tells the caller which subscriptions
to remove or create and whether to enqueue paint or role work.

A backdrop row holds effective scheme, presence of authored accent,
accent ARGB, two background RGBA words, role, five material words and
the field-kind bit. The K pass composites root first. It distinguishes
a transparent but authored colour from an absent value with bit 32.
A text surface of zero is unbacked. A surface of one requests OnPrimary.
Other surfaces carry a tagged background for the contrast calculation.
The inset operation comes from the core engine. Schema lookups read the
unmodified kernel schema image with its own offset reader. The single
precision power function comes from base snapshot 006.

## Reproduction

Run `./colours/check.sh` from the crate. The reference captures the
material helper, scheme inheritance, roles and effective backdrops from
the configured colour tests, with extra ordinal, tint and palette
boundaries. It sorts independent calls and collapses exact duplicates.
The shared replacement test checks that a parent change reaches the
subscriber and that removing the subscriber retires both directions of
the index. All platform powf differences are recorded separately from
the libm 0.2.16 comparison. `./colours/check.sh audit` repeats the
mechanical sample. `./colours/check.sh bench` runs nine pairs of
200,000 palette imports. Inputs are in the native word representation
of each side before timing. Each line prints Rust then K nanoseconds.

The three implementation files contain 401 K lines. Group scaffolding
includes 375 Rust adapter lines, 496 Rust oracle lines, 264 K replay
lines, 102 Python lines and ten shell lines. These counts exclude
generated bindings, provider copies and the parent check utilities.

## Retained colour scopes

The session lends a zeroed bank to `ah_scope_store`. K allocates
six-word rows from the bank and links them by descending bit masks.
Leaves contain a node ID and the frozen AhScopeKey fields. Internal
nodes distinguish the highest differing ID bit, so a lookup visits
at most 32 branches. Removal returns a leaf and any redundant fork
to the free list. A short insert returns all ones before changing
the links. Grow the same zero-extended bank and retry. A bank with
four header words and 2n−1 rows fits n live entries. Operations
0–4 read, write, remove, reset and count. The created session,
scope walks and whole-delta encoder share this API. An unmodified
standalone Rust unit test creates a HashMap explicitly. A test-only
implementation lets it lend that map through the same interface.
