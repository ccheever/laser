// @ref LLP 0046.048#trail-rehearsal — perturb unspecified upper halves.
.text
.globl _dirty_feed
_dirty_feed:
    movk x1,#0xbeef,lsl #48
    movk x3,#0xfeed,lsl #32
    movk x4,#0x1357,lsl #48
    br x6
.globl _dirty_fare
_dirty_fare:
    movk x1,#0xabcd,lsl #32
    movk x2,#0x7654,lsl #48
    br x4
