# Dye Shuttle

A strip printer has 16 shuttles and 32 dye pots. Each shuttle sits at a pot.
Each pot points to another pot or itself. Printing a strip can change the dye
and move the shuttle. A separate stroke can move several shuttles together.

## C interface and caller contract

```c
#include <stdint.h>
int32_t ds_set(uint8_t *s, const uint8_t *p, uint32_t n);
int32_t ds_pull(uint8_t *s, const uint8_t *p, uint32_t n,
                uint8_t *q, uint32_t cap);
int32_t ds_dip(uint8_t *s, uint16_t mask);
```

Use the native C ABI on Arm64 macOS. One thread makes all calls, without
overlap or reentry. Each printer has its own 96 readable and writable
bytes at s, initially all zero. Keep them at the same address for its
lifetime. Only these calls may change them. Calls on independent printers
can interleave. All persistent information lives in those 96 bytes.

For each call p supplies n readable bytes and q supplies cap readable and
writable bytes. Each length is in 0 through 2,147,483,647. Each buffer
(including s) is initialized, contiguous, aligned to one byte and within
one live allocation. Live states, p and q are pairwise disjoint but may
be adjacent. No outside access during a call. Only a zero-length p or q
may be null. It may instead point to a live byte.
Never access a zero-length buffer or write to p. The caller can reuse
p and q immediately after return.

Indices and offsets count from zero. Each state field is one unsigned byte.
Bytes 2i and 2i+1 hold the current pot and hop count of shuttle i (0–15).
Bytes 32+2j and 33+2j hold the next pot and tint of pot j (0–31). A move
replaces the current pot by the one reached after exactly the shuttle's
hop count of next links, even on cycles. Zero hops stays put.

On error return the specified negative number and change nothing. On
success change only the specified bytes. Use mathematical integers except
for explicit byte operations and remainders. Use bounded local storage,
no heap, no external libraries beyond system compiler support, no I/O
and no other observable effects.

## ds_set

If n is not a multiple of three return −1. Otherwise split p into
three-byte records (tag, pot, value), one unsigned byte each.
Check triples in input order, using this order within each triple.

1. Tag above 47 gives −2.
2. Pot above 31 gives −3.
3. For tag below 16, value above 7 gives −4.

The first failing triple wins. On success apply the triples in order.
A tag below 16 sets that shuttle's current pot and hop count to pot and
value. Otherwise set the next pot and tint of pot (tag − 16) to pot and
value. Last setting per tag wins. Return 0, also for no triples.

<div style="break-before: page"></div>

## ds_pull

Read p as an unsigned two-byte little-endian count k, then k consecutive
nine-byte descriptors, then all remaining bytes as a common pool. Each
descriptor gives an unsigned shuttle byte, a four-byte offset in bytes
from the start of the pool and a four-byte length in bytes. Both four-byte
fields are unsigned little-endian.
In this order check for errors.

1. If n < 2 or n < 2 + 9k return −5.
2. In descriptor order, check shuttle above 15 (−6), then offset + length
   greater than pool size (−7). Take the first failure. An empty strip
   may start at the end of the pool.
3. If the sum of all lengths exceeds cap return −8.

On success concatenate the printed strips into q starting at byte zero.
Return the number of bytes printed and leave the rest of q alone.
Pool ranges may overlap, repeat or come in any order. Unused bytes are
ignored. Zero descriptors print nothing and change nothing.

Process descriptors in order, using all earlier changes. Start each strip
at its shuttle's current pot. For each integer t from 0 up to but excluding
length, print pool[offset + t] XOR that pot's current tint. Immediately set
that pot's tint to (current tint + printed byte + 1) modulo 256.
After the strip, even an empty one, move the shuttle once.

## ds_dip

Select shuttle i if bit i of mask is one, least significant bit first.
Move each selected shuttle once. Each adds the tint of its starting pot
to the tint at its destination. Use the positions and tints at call entry
for every move and contribution. For each pot keep its original tint plus
all contributions to it, modulo 256. Include moves back to the same pot
and count each selected shuttle separately. Return 0.

## Worked calls

These calls follow one another from zero state. Bytes are hex, other
numbers decimal. Input length n is the number of bytes shown.

* `ds_set` with `00 01 01  11 02 FE  12 01 05` returns 0. Shuttle 0 is at
  pot 1 with one hop. Pots 1 and 2 point to each other.
* `ds_pull` with cap 3 and
  `01 00  00 00 00 00 00 02 00 00 00  01 03` prints `FF FD` and returns 2.
  Pot 1 goes from FE to FE to FC. Shuttle 0 ends at pot 2.
* `ds_dip` with mask 1 returns 0. Shuttle 0 returns to pot 1, whose tint
  becomes 01 (FC + 05). Pot 2 still has tint 05.
