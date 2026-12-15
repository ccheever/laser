# Patch input loans

The section and joined pairs in this directory use 4266caa27, before
the earlier space check and reuse of the signed input buffer. Run
`./patch/check.sh bench` and `./check.sh joined-bench` from the grid root.
Both commands compare 16 trees through 32 edits before timing. The
section replaces only the two simple grid patch files. Each pair
measures 256 transactions followed by a second Rust control pass.
