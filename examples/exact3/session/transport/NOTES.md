## For the lead

Use sources.order and oracle/render.py. Copy checksum.lsrk and radix.lsrk
from vendor/base to the module directory if they are not yet staged.
No layout changes requested.

The joined suite currently selects group renderers by name. Add
`"transport"` to the tuple that uses oracle/render.py in cases()
in session/oracle/suite.py. No source transform beyond the normal
vendor and import handling is needed. The client file also uses the
private completion check from directories.lsrk. Both names in
sources.order after the vendor entries must be in the same module.
