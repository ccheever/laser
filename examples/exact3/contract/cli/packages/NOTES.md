## For the lead

The frozen kinds 22 through 25 and 80 through 81 have the fields this
group needs. No shared layout change requested.

Use oracle/join.py to stage the private module store and syntax lexer
helpers for reader and permissions. The reader includes json_types
internally. Link the standalone JSON predicate tests in a separate
Wasm build to avoid duplicate public symbols. Both native libraries
use the group symbol prefixes. The query ABI is provisional. The full
file and package view projections still need the syntax, graph and
lowering passes. No consumer should treat a successful identity or
schema operation query as admission of the complete declaration.

At compiler 3214567e, five libraries link against CLI tests via
oracle/suites.py and oracle/adapter/install.py in a fresh stock copy.
Control probes are standalone. The integration harness compares exact
test names, records failures and refuses a missing packages.rs trace.
The lead can reuse these bindings after coordinating the Rust overlays
for declaration.rs and package_views.rs. Do not treat the current
package adapter as a replacement for target preflight or graph loading.
The shape output uses the module store, with the original span ID
preserved in rows 33, 37 and 38. A complete join still needs a caller
that retains this store alongside the published syntax document.
