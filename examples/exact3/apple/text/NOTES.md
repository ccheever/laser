## For the lead

Keep the shared record layouts. The text check keeps the lead's build mode,
unit.rs and libapple_text.a contract. No shared type change requested.

## Design context

LLP 0041#decision and LLP 0041.004#one-decision-before-verification cover
evidence scope and portable widths. LLP 0037#can-the-writer-describe-its-result
motivates comparing the bytes and offsets as well as returned counts.

The native handoff now also includes libstyled.a, libbucket.a, libflow.a,
libfonts.a and libappletexttier.a through APPLE_LIBRARIES. The bindings are
installed in scratch by oracle/unit.py. The lead still loads unit.rs and
libapple_text.a. The group check force-loads all six archives.

The session and revision APIs retain their shared owners. This group
receives the host's measured text, prepared lines and resolved engine at
the existing call points. It creates no duplicate session or revision
table. The adapter uses the real Apple provider for the callback pointer
and the shaper. The typed provider gaps in ../NEEDS.md still apply.

The lead can use the shared hook and label providers without changes.
The remaining gaps are the keyed per-window hash, live engine and registry access during boot, retained
CTFont and prepared jobs through reflow, and a generation-bound wire
loan. The owner ABI refuses a returned Slice[u8]. The current adapter
copies into caller storage. The K-linked origin tests reached no text
binding. Keep all five rows at rung 2.

## Tier-2 integration on 3214567e

The manifest also exports libflow.a and libfonts.a. The font owner imports
AppleFont from the lead's types.lsrk. Its stack field carries the resolved
face index, size carries f32 bits, and handle carries one host CTFont retain.
The group-private AppleTextBlock in records/blocks.lsrk belongs to reflow.
The host resolves a paragraph index to its Prepared object and services
measurement or shaping. Only the K flow schedules passes and emission.

## Window cache handoff

AppleBucket consumes a projected run and paragraph and raw measurement
facts. It checks styles, edges, inline presence, vertical offer, exclusions
and both atom lengths. The adapter converts references and calls the
original RandomState. The K window_slot method selects the bucket. Future
support for a keyed hash provider would close the remaining host boundary.
The existing PLAN.md explicitly keeps that call with the host.

## Independent audit follow-up

The text gate hashes the generated scalar replay separately from the
lead's complete driver. A change to the driver can reuse a sweep only
when its effective K, fixed tests, vectors, vendored inputs, runner and
compiler still match. Mutation inputs are checked before starting Cargo.
The callback and cache examples now exercise an adapter substitution and
early return, respectively. Empty run lists reach AppleBucket.candidate
with zero projected words. The original platform still supplies the miss.
No shared files or exported signatures changed.
