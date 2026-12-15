# Session text

The [crate interface](../README.md) names the public operations.
The session lends a clock, keyed measurement table, byte store and
glyph face cursor. K owns key formation and retirement. A miss returns
a measurement request. The session lends it to the platform after
releasing the table, then supplies the result to K. Reentrant calls
can therefore advance the clock before insertion. The VM owns strings
and environment handles. K chooses the next guard operation from each
completion. The caller releases all backing buffers at session teardown.
