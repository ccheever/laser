# Expression group

## For the lead

Use sources.txt after cursor. No shared schema change requested.
Line counts here use wc -l at the pin, as in the lane brief. Each row
in the initial aggregate inventory counts one more line.

Use the original EOF count after cs_ex_expand. The combined entry
points are cs_ex_parse for expression rows and cs_ex_next for child
requests and constructors. For a parent with a CsTree, pass the reply
frame and resolved schema fields to cs_ex_commit. It returns a checked
row ID. The Rust adapter exercises the constructor stream in isolation
from the other groups' adapters. Wiring all productions to one shared
document remains an assembly task. The groups need no new fields.

The group check now reports a scratch evidence.json path on success.
The committed evidence is a snapshot from a clean archive. Refresh it
by copying that output after a successful check. The runtime adapter
comparison uses two processes. On corpus failures the generated
executable and both scratch crates remain available for reproduction.
The four wc -l rows appear only in this group's ledger.

The second audit confirmed the shared vendor/base refresh to 006.
The expression check verified all four files with zero replacements.
The optional cs_ex_suffix binding now takes a number flag before bits.
No other syntax group calls this binding. The element argument parser
uses continuation 8 for shorthand replies. Keep word 1 of its frame
unchanged when returning a child result.

For the expression log's retired-else tag 3, word 1 remains the else
token. Words 2 and 3 now carry the K-generated diagnostic and replacement
text range IDs. The cursor map keeps its existing four-word format.
When translating this tag for the cursor, use the else token and zero
the two payload words after reading the text.
