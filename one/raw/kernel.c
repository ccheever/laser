// The same kernel as kernel.lsrr, in C and assembly, as somebody would write it by hand. For the size only.
#include <stdint.h>
typedef uint64_t u64; typedef uint32_t u32; typedef uint8_t u8;
#define REG(a) (*(volatile u32 *)(a))
#define UART 0x09000000ul
#define GICD 0x08000000ul
#define GICC 0x08010000ul
static struct { u64 ticks, due, step; } clock_;
static void say(const char *s) { for (; *s; s++) { while (REG(UART + 0x18) & 32); REG(UART) = (u8)*s; } }
static void number(u64 x) { char d[21]; int at = 20; d[20] = 0; do d[--at] = '0' + x % 10; while (x /= 10); say(d + at); }
static u64 now(void) { u64 x; __asm__ volatile("isb\n mrs %0, cntpct_el0" : "=r"(x)); return x; }
static void set_due(u64 at) { __asm__ volatile("msr cntp_cval_el0, %0\n msr cntp_ctl_el0, %1\n isb" :: "r"(at), "r"(1ul)); }
_Noreturn void off(void) { __asm__ volatile("msr daifset, #2"); for (;;) { register u64 x0 __asm__("x0") = 0x84000008; __asm__ volatile("hvc #0" : "+r"(x0)); } }
void interrupted(void) {
    u32 id = REG(GICC + 0xc);
    if (id >= 1020) return;
    if (id == 30) {
        u64 due = __atomic_load_n(&clock_.due, __ATOMIC_SEQ_CST) + __atomic_load_n(&clock_.step, __ATOMIC_SEQ_CST);
        __atomic_store_n(&clock_.due, due, __ATOMIC_SEQ_CST); set_due(due); __atomic_fetch_add(&clock_.ticks, 1, __ATOMIC_SEQ_CST);
    }
    REG(GICC + 0x10) = id;
}
_Noreturn void fault(u64 kind, u64 at) { say("fault "); number(kind); say(" at "); number(at); say("\n"); off(); }
void kernel(void) {
    extern char vectors[]; u64 rate, begin, last, per;
    say("hello from C\n");
    __asm__ volatile("mrs %0, cntfrq_el0" : "=r"(rate));
    begin = last = now(); per = rate / 1000000; if (!per) per = 1;
    clock_.step = rate / 100; clock_.due = begin + rate / 100;
    REG(GICD) = 1; REG(GICD + 0x100) = 1u << 30; REG(GICC + 4) = 0xff; REG(GICC) = 1; __asm__ volatile("isb");
    set_due(begin + rate / 100);
    __asm__ volatile("msr vbar_el1, %0\n isb\n msr daifclr, #2" :: "r"(vectors));
    for (u64 i = 0; i < 20; i++) {
        while (__atomic_load_n(&clock_.ticks, __ATOMIC_SEQ_CST) <= i) __asm__ volatile("wfi");
        u64 at = now();
        say("tick "); number(i + 1); say(" after "); number((at - last) / per); say(" us\n");
        last = at;
    }
    say("all in "); number((last - begin) / per); say(" us\n");
    off();
}
__asm__(".text\n.globl start\nstart: mov x9, #0x44000000\n mov sp, x9\n bl kernel\n"
"unexpected: mrs x0, esr_el1\n mrs x1, elr_el1\n bl fault\n"
"irq: sub sp, sp, #192\n stp x0, x1, [sp]\n stp x2, x3, [sp, #16]\n stp x4, x5, [sp, #32]\n stp x6, x7, [sp, #48]\n stp x8, x9, [sp, #64]\n stp x10, x11, [sp, #80]\n stp x12, x13, [sp, #96]\n"
" stp x14, x15, [sp, #112]\n stp x16, x17, [sp, #128]\n stp x18, x30, [sp, #144]\n mrs x9, elr_el1\n mrs x10, spsr_el1\n stp x9, x10, [sp, #160]\n bl interrupted\n ldp x9, x10, [sp, #160]\n"
" msr elr_el1, x9\n msr spsr_el1, x10\n ldp x18, x30, [sp, #144]\n ldp x16, x17, [sp, #128]\n ldp x14, x15, [sp, #112]\n ldp x12, x13, [sp, #96]\n ldp x10, x11, [sp, #80]\n ldp x8, x9, [sp, #64]\n"
" ldp x6, x7, [sp, #48]\n ldp x4, x5, [sp, #32]\n ldp x2, x3, [sp, #16]\n ldp x0, x1, [sp]\n add sp, sp, #192\n eret\n"
".balign 2048\nvectors: .rept 5\n b unexpected\n .balign 128\n .endr\n b irq\n .balign 128\n .rept 9\n b unexpected\n .balign 128\n .endr\n b unexpected\n");
