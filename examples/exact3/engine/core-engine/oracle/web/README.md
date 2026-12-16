# Web settlement comparison

Run `./oracle/web/check.sh` from the core-engine directory with the
lane environment. The driver creates a disposable copy of the Rust
pin and uses the opening and settlement code from web/src/snapshot.rs.
The products example calls that code after admission and omits the
independent census step. It observes four manifest URL states with
the original products data, a renamed product, malformed JSON and an
absent reply. The original, edited and malformed inputs follow
web/tests/products.rs. The missing reply here reaches settlement
directly, without the publication path's file checks.

The driver records the ordered batches, verdicts, failed resources,
diagnostic, roots, node IDs, parent, site, inactivity and child order.
Each replay interns exact URLs, assigns body and capability handles and
uses the provider's recorded responses. The K job must request each
delivery at the correct point, publish or refuse, and return the same
roots and children. The parent column populates the arena. The reference
links come from independent child iteration. The root and child lists
must visit every supplied node once. A negative run reverses the failed
resource test in a scratch copy.

This exercises the engine interface with real provider responses.
It does not replace the live Rust provider or the web product test.
