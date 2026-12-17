// @ref LLP 0046.044.005#review-revision — the observer is private
// to one sequential test. Its assembly does not touch the leaf's
// arguments, results or any stack slots.
typedef struct {
    uint64_t expected[48][2], before[21], after[21], result, returned, link;
} Watch;
_Static_assert(offsetof(Watch,before)==768 && offsetof(Watch,after)==936 &&
               offsetof(Watch,result)==1104 && offsetof(Watch,returned)==1112 &&
               offsetof(Watch,link)==1120, "observer layout");
static Watch watch;
extern const uint32_t laser_site[5];
extern void laser_enter(void), laser_leave(void);
_Noreturn void laser_mismatch(void) { fail("physical register at entry"); abort(); }

static void destination(size_t i,uintptr_t expected) {
    uint32_t op=laser_site[i];
    int64_t delta=op&0x03ffffffu;
    if (delta>=0x02000000) delta-=0x04000000;
    if ((op>>26)!=0x25 || (uintptr_t)&laser_site[i]+4*delta!=expected)
        fail("direct branch destination");
}
static void linked_site(void) {
    // cbz x16, .+8 before each of the two optional observations.
    if (laser_site[0]!=0xb4000050u || laser_site[3]!=0xb4000050u)
        fail("direct observer condition");
    destination(1,(uintptr_t)&laser_enter);
    destination(2,(uintptr_t)trial_begin);
    destination(4,(uintptr_t)&laser_leave);
}
typedef uint64_t Pair __attribute__((vector_size(16)));
static __attribute__((noinline)) uint64_t
physical(const uint64_t *v,const void *const *p,int observe) {
    if (observe) {
        memcpy(watch.expected,frame.reg,sizeof watch.expected);
        watch.returned=0;
    }
    /* VALUES */
    register Watch *observer __asm__("x16")=observe ? &watch : NULL;
    /* PINS */
    __asm__ volatile(
        ".globl _laser_site\n.alt_entry _laser_site\n_laser_site:\n"
        "cbz x16,1f\nbl _laser_enter\n1:\nbl _laser_trial\n"
        "cbz x16,2f\nbl _laser_leave\n2:\n"
        : /* OPERANDS */ : : /* KILLS */);
    uint64_t result=/* RESULT */;
    if (observe) {
        if (observer!=&watch || watch.returned!=1 || watch.result!=result)
            fail("physical register at return");
        if (memcmp(watch.before,watch.after,sizeof watch.before)) fail("caller state changed");
    }
    return /* WIDTH */result;
}
