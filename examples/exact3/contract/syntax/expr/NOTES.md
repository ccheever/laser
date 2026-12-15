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
