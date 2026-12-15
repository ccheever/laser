# Session wait study

The first slice uses the counter formatter in base 006. Revision 6
against wanted 7 with applied 7 is the distinguishing refusal. Replaying
the entire diagnostic also checks that no counter disappears on a miss.
The other vectors cover equality, zero, larger counters, hostless mode
and seeded u64 values. The slice uses caller storage and a 20-byte
conversion buffer. It neither allocates a string nor retains a revision.
