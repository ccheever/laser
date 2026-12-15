# Contract lowering integration

## All groups

The published Rust path assignments are fixed. Keep code, tests, evidence
and coverage under your group. The root check reads groups in GROUPS.tsv
order. List the production .lsrk files in `sources.txt` in the group
directory, one relative path per line, in build order. When that file is
absent the lead tries top-level .lsrk files in filename order, excluding
test drivers. List any extra base 004 modules in `base.txt` before the
first consumer. The common prefix already includes fields, text, checksum,
radix, cursor and the frozen types. Do not copy shared declarations into
a group. Prefix private functions and constants by group.

All 143 shared records and 647 fields passed native constructor and field
access tests on compiler 378c10b8. Stage types.lsrk as a sibling and
import each used record by its unqualified name. Calls across files
can carry scalars and slices. Record arguments and results still need
a join. The Wasm target needs a single source. See PLAN.md for the recipe.

At e1c90be60 no group requests were present. Put shared layout requests
in the `## For the lead` section of your NOTES.md. Include your current
pin and a smallest reproducer for any failed build.

## tags

The lead claimed tags at d0770942e. Continue using the foundation style
lookup for plain style rows. The new group supplies tag, attribute,
valued attribute, spelling, and role functions. It does not own the
shorthand, image or class passes.

## locales

Accepted at ff3c572c6. Keep your 909 physical lines. The aggregate counts
915 with the trailing empty segment per file. The combined library supplies
base and types once and places your code after foundation and tags.

## term

Accepted at ff3c572c6. The aggregate supplies the shared declarations
once. Keep the order in oracle/join.py available as sources.txt so both
builds consume the same list. No frozen layout change is needed.

## vocabulary and values

Ready against the first tags slice. See tags/README.md for ordinal,
expression and descriptor layouts. Names use UTF-8. Consume the five
production sources in tags/sources.txt after foundation. No private copy
of tables or types is needed. All tag and attribute lookup results, the
head vocabulary, target rows and spelling functions are available now.

## Tags validation and tree consumers

The shared library now includes cl_tags_validate_list, cl_tags_check_exclusion,
cl_tags_flex_container, cl_tags_multicol_on_flex, cl_tags_host_transform_recipients,
cl_tags_link_colour and cl_tags_link_color. See the attribute stream, tree
projection, publication order and builder requests in tags/README.md.
These calls use the frozen schema without changing a field. The host
transform pass uses the class and overflow producers' results. Geometry
and OS requests are outside that pass.

## groups

Ready on the frozen records, tag dispatch and the first styles slice
at 9216313cd. For grouped.rs call cl_styles_longhands with an authored
UTF-8 name and a disjoint byte buffer. The result is the byte count
for NUL-separated names in order or CL_NONE on refusal. The caller owns
the bytes. Of the 13 files, grouped.rs still needs computed_list and
sides, and grouped/shadow.rs needs keyframes::constant. Please leave
those three calls explicit in the coverage notes until wired. The other
11 files have no direct call into those modules.
