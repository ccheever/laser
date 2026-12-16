## For the lead

Keep the frozen schema. For the root trace and owner to consume the
published index helpers directly, in oracle/trace.py insert the text
of shared/index_types.lsrk and shared/index_views.lsrk (elide both
from lines) between types.lsrk and the UTF-8 functions in join().
Include the declarations exactly once in combined.py. Update existing
observer and anchor mutation targets together with the shared call
sites. The current parent join omits both shared modules. Retain
the original oracle, adapter and tests until both checks exercise the
new path. The group check uses the published interfaces alongside
the fixed owner join.

The group coverage.csv supersedes the three inherited root rows as
specified by oracle/ledger.py. Remove the obsolete root fallback when
handing off. The overlay must continue to report the stock census.
