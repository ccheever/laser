# Willow clear trial

Loop heads in zero-based words (original, trial) are (7, 7). In both,
word 13 branches back to word 7 or falls through to word 14.

Physical register pairs (original, trial) at each loop head and on the
taken back edge are

- Scalar (0, 0) for the tile address, (1, 1) for the remaining word
  count in w1, (2, 2) for the unchanged output address, and (3, 9)
  for the zero success result.
- Vector (0, 4) for all 128 bits of the repeated zero word.
- The implicit return address is also unchanged, scalar (30, 30).
  Neither body reads incoming flags. Both branches at 13 consume the
  flags for the same subtraction.

The trial moves the decrement from word 12 to word 7. It crosses four
paired stores and the address update. None of those instructions use
the count or write flags. The stores still write bytes at offsets 0,
32, 64 and 96 in that order before advancing by 128 bytes. The guard
branches at 0, 2 and 5 still reject zero, excessive and unaligned word
counts in that order. Failure writes only 0xffffffff to [x2]. Success
writes zero there after the last tile. Both return w0 = 0.

The earlier decrement separates the flag producer from its branch but
keeps NZCV live through five intervening instructions. A later change
from add to adds would silently break that dependency. The scalar bind
lets one edit rename every result operand. Changing the vector requires
coordinating v4, v4.4s and both q4 spellings. Inspecting the expanded
rows helped locate the back edge after the compile-time loop.

The wrong variant uses the last store offset, 96, as the tile stride
at word 12. A single tile hides the error. For 64 words, tile two
repeats bytes 96 through 127 and omits bytes 224 through 255. That
changes the back-edge address despite identical clobbers and branches.

The requested entry queries reported 19 words each, with matching
declared and written clobbers x0, x1, x9, v4 and nzcv. Only word 12
differs between the two variants. Both are unproved and unselectable.
Neither was executed. I have no timing measurements.
