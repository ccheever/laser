# Grant diagnostics

The lexer borrows valid UTF-8 bytes and publishes literal ranges in declaration
order. Each CliLit row on this boundary is start, exclusive end, joined, grant.
The first two words represent a borrowed string. Offsets and stacks use at
most one entry per input byte plus the final offset. No caller decides which
literal counts as a grant. The adaptation copies returned text into the
original String fields before dropping the source.

The keys reader loans byte ranges in the concatenated literals, preserving
duplicates. The escape decoder writes UTF-8. Each function returns its
output length in elements. Minus one is a short loan, minus two is the
original reader's None and minus three rejects malformed input ranges or
encoding. The escape decoder treats invalid input bytes as None. The
adapter works on Rust str and supplies complete buffers.

The harness copies the six original tests to scratch, records their lexer
inputs and calls the original Rust on those inputs. The integration overlay
keeps all test bytes. Additional vectors exercise keyword and macro boundaries,
malformed attributes, escapes, Unicode and unwritten keys. The seeded driver
compares all three readers separately and checks their rejection paths. The
same lexer cases are used to mutate tokens and keywords through the public
lexer. The two helper modules are private to the group.
