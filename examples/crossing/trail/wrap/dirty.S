// @ref LLP 0049.017.011#following-the-outer-call
// Test fixture. The K procedure must use the low word of each u32.
.text
.globl _dirty_settle
_dirty_settle:
    movk x1,#0xbeef,lsl #48
    movk x3,#0xfeed,lsl #32
    movk x4,#0x1357,lsl #48
    movk x5,#0xf00d,lsl #32
    b _elm_settle
