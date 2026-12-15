# Role experiments

The native and Wasm production builds accepted schema ROM lookups.
The first replay applied take to an exclusive slice and got LSR0105
and LSR1003. Using take_mut restored exclusive access. The first
Wasm proof then reported a cutpoint failure at three loops in
ks_replay_role. Extracting the field comparison and literal checks
as helpers passed verification without dropping a loop. All 25
focused tests passed on the three native arms and Node.

The first integrated compile reported E0599 for overrides and
generation. The overlay matched the beginning of the comment for
the plural method when removing find. Matching the full singular
reference removed only find. The integrated example then matched
all 579 stock records. It fills the platform table, reuses slots
zero and 1023 and checks the new fallback after saturation.

The first platform sweep stopped before seeding when a new replay
mixed precedence classes (LSR0010), then used the reserved binding
out (LSR0002). Parenthesizing the shift and renaming the buffer
restored the unchanged control. The new report tests compare the
whole published table and generation after every call, including
repeated payloads, tint retention and replacement of only one
appearance. The integrated run now matched 598 records.

The initial role scan let four changes through. Empty and lower
camel-case custom names expose two of them. Exact-capacity and
short-buffer probes address all three initial session survivors.
The K arrays for session edits have one head per possible u8. The
report workspace has two entries per role or permitted platform
id. Neither imposes an input count limit. The report order uses
the encoded reference and appearance ordering of the original map.

A change that ignored a reduction in report count initially passed.
Removing Canvas shifted a later tint into its place, so the comparison
already saw a different key. Added a singleton platform report and a
transition back to the empty table to isolate the count change.

[observed] The three buffer mutations in session now fail, as do
the empty-name and lower camel-case changes. The invalid-prefix
test distinguishes a dropped UTF-8 guard from a normal miss in
the literal scanner. The extra focused replay now has 27 passing
tests on native O3, ASan with UBSan, Pilot and Node Wasm. The
standalone run started with 26 and the combined root run gets
the new guard. See mutation-survivors.tsv for equivalent cases.
