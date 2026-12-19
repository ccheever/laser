.text
.globl _dirty_charge
_dirty_charge:
    movk x1,#0xbeef,lsl #48
    movk x3,#0xfeed,lsl #32
    movk x4,#0x1357,lsl #48
    br x6
