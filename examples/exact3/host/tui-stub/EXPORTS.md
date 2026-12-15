# Stable TUI K interface

Copy each module unchanged into the consumer's K project. Import names
from the module defining them. Existing numeric request, completion
and message descriptors remain in types.lsrk. New records have distinct
names. Each caller owns its arenas and keeps both arenas alive for the
duration of any use of their rows. An index is local to that pair.

## shared/text.lsrk

* TuiText holds role, start and count as u32 in this order. A role is
  selected by the consumer. Ranges index the caller's byte arena.
* tui_text_create appends the bytes and publishes one row. The result
  is its index or 0xffffffff on refusal.
* tui_text_find returns the first matching role and exact bytes or
  0xffffffff. The caller supplies only rows published by this owner.
* tui_text_edit replaces one live row's byte range and retains its role.
  Prior ranges remain readable. An unknown index or failed allocation
  returns false without publishing a change. Failed appends may consume
  unreferenced bytes. Release the arena after the transaction.
* tui_text_copy requires room for the published range and copies that
  range into an initialized destination.

The owner preserves bytes, including NUL. Consumers accepting untrusted
text validate UTF-8 before publishing. See shared/text_test.lsrk for
a sibling consumer and for bounded storage refusal.
