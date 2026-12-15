## For the lead

No record changes requested. at_failure_class takes an AtFailure tag
and returns its exit rank. Zero rejects an invalid tag.

Please normalize leading pairs of spaces to tabs in the scratch
join in oracle/combined.py before compiling. Base 006 digest.lsrk
uses two spaces per level and text.lsrk uses tabs. The compiler
refuses the raw concatenation with “mixed indentation”. Use
`re.sub(r"^(?:  )+", lambda m: "\t"*(len(m[0])//2), body, flags=re.M)`
on each body. The local check does this in scratch.
