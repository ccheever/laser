# Forma integration

The [manifest](GROUPS.tsv) is authoritative for the current split.
Core includes grammar. Color includes parameters and icons. Every
group may start from the [frozen schema](types.lsrk). Current ABI
details and the source selection rules are in [PLAN.md](PLAN.md).
Use the caller's LANE_ROOT in check.sh. Run checks and write build
artifacts in a group-specific directory below its scratch directory.
Keep test-only functions out of the production join.

At the first merge, a4758abd, no group checks or requests had landed.
The native import probe passed for all 104 records. Only import the
ones a file uses. Layout revision 1a stands.
