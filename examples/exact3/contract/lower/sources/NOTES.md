## For the lead

Use the group after foundation. The existing ClFetch and ClSurfaceType
layouts need no edits. Coverage counts match the lead inventory, including
the empty line after a terminal newline.

Compiler 378c10b8. sources.txt lists the body order. The table from base
005 is unchanged from 004. Use the shared Ct layouts and URL once.

The aggregate supplies plan/types through term. Both assets and sources
list vendor/plan/sources.lsrk in sources.txt. These match byte for byte
and groups.py deduplicates them. Listing ../plan/semantics/sources in
base.txt instead produced a duplicate PLAN_STATIC_PAGES at 1a87b8946.
The local build includes this dependency in oracle/join.py.
