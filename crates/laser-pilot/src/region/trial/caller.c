// @ref LLP 0046.044.004#proposal — roots stay live across the whole
// caller. Each invocation borrows exactly the recorded subranges.
_Static_assert(OUTER<=64, "caller argument slots");
extern uint32_t laser_outer(const uint64_t *,void *const *,uint64_t *);
static uint64_t original[64], remaining, case_steps;
static void *roots[64];
static unsigned char *shadow[64];

static void boundaries(void) {
    for (int i=0;i<OUTER;i++) if (storage[i]) {
        for (size_t j=0;j<16;j++)
            if (storage[i][j]!=0x76 || storage[i][16+original[i]+j]!=0x76) fail("outer boundary");
    }
}

uint64_t laser_inner(const uint64_t *values,const void *const *ptr) {
    ++ordinal;
    if (!remaining) fail("unexpected region call");
    --remaining;
    memset(&frame,0,sizeof frame);
    size_t root[64]={0}, start[64]={0};
    for (int i=0;i<NARGS;i++) {
        if (!width[i]) continue;
        uint64_t j=number(), offset=number(), w=width[i];
        if (j>=OUTER || outer_width[j]!=w || (edit[i] && !outer_edit[j])) fail("view permission");
        if (offset>original[j]/w || values[i]>original[j]/w-offset) fail("loan extent");
        root[i]=j;
        start[i]=offset*w;
        uintptr_t base=(uintptr_t)ptr[i];
        if (base!=(uintptr_t)roots[j]+start[i] || base%w) fail("loan origin or offset");
        frame.bounds[i][0]=base;
        frame.bounds[i][1]=base+values[i]*w;
        if (!values[i]) continue;
        for (int k=0;k<i;k++)
            if (width[k] && values[k] && (edit[k] || edit[i]) &&
                base<frame.bounds[k][1] && frame.bounds[k][0]<frame.bounds[i][1])
                fail("aliased edit");
    }
    uint64_t n=number();
    if (n>LIMIT-case_steps) fail("cumulative guarded allowance");
    case_steps+=n;
    for (int i=0;i<NARGS;i++) {
        arg[i]=width[i] ? values[i]*width[i] : values[i];
        if (number()!=arg[i]) fail("call argument");
        if (width[i]) equal(ptr[i],arg[i],"call input");
    }
    boundaries();
    for (int i=0;i<OUTER;i++) if (roots[i]) memcpy(shadow[i],roots[i],original[i]);
#ifdef DIRECT
    invoke(n,values,ptr);
#else
    invoke(n);
#endif
    for (int i=0;i<NARGS;i++) if (width[i]) {
        equal(ptr[i],arg[i],"call output");
        if (edit[i]) memcpy(shadow[root[i]]+start[i],ptr[i],arg[i]);
    }
    boundaries();
    for (int i=0;i<OUTER;i++)
        if (roots[i] && memcmp(shadow[i],roots[i],original[i])) fail("edit outside loan");
    return /* RETURN */;
}

int main(void) {
    linked();
    uint64_t count=number();
    if (!count) fail("empty trial");
    for (line=1;line<=count;++line) {
        ordinal=charged=case_steps=0;
        uint64_t values[64]={0}, result=0;
        for (int i=0;i<OUTER;i++) {
            if (outer_width[i]) {
                view(i,outer_width[i]);
                roots[i]=storage[i]+16;
                shadow[i]=malloc(arg[i]+1);
                if (!shadow[i]) fail("caller snapshot");
                values[i]=arg[i]/outer_width[i];
            } else {
                scalar(i,outer_scalar[i]);
                values[i]=arg[i];
            }
            original[i]=arg[i];
        }
        remaining=number();
        if (laser_outer(values,roots,&result)) fail("native caller trapped");
        if (remaining) fail("missing region call");
        if (number()!=result) fail("caller result");
        boundaries();
        for (int i=0;i<OUTER;i++) if (storage[i]) {
            equal(roots[i],original[i],"caller view");
            free(shadow[i]);
            free(storage[i]);
            storage[i]=roots[i]=NULL;
        }
    }
    if (getchar()!=EOF || ferror(stdin)) fail("unexpected trailing bytes or read failure");
    printf("%llu %llu %llu\n",(unsigned long long)count,(unsigned long long)total,
           (unsigned long long)peak);
    return 0;
}
