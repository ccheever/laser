// @ref LLP 0046.044.004#comparison-design — fixed private benchmark.
// Appended to the checked driver's prefix through bind_frame(). Only
// this caller forwards the first six arguments in this exact order.
#include "laser_rt.h"
extern uint32_t laser_outer(const uint64_t *,void *const *,uint64_t *);
extern uint32_t laser_quick(const uint64_t *,void *const *,uint64_t *);
static uint64_t lengths[6], budget;
static const void *roots[6];
static int ready, called;
#ifdef LOCAL_ENTRY
extern uint32_t wide_outer(const uint64_t *,void *const *,uint64_t *);
#endif
#ifdef DIRECT
static int observe;
void monitor_registers(int active) {
    observe=active;
}
#endif
void prepare_image(void) {
    linked();
    ready=1;
}

uint64_t laser_inner(const uint64_t *v,const void *const *ptr) {
    if (!ready || called || v[6]>budget) fail("unexpected call");
    called=1;
#ifdef LOCAL_ENTRY
    Frame local;
    uint64_t sizes[7];
    #define frame local
    #define arg sizes
#endif
    for (int i=0;i<6;i++) {
        if (ptr[i]!=roots[i] || v[i]!=lengths[i]) fail("unexpected loan");
        uint64_t w=i<2?4:8;
        if (v[i]>UINT32_MAX) fail("view count");
        uint64_t lo=(uintptr_t)ptr[i], size=v[i]*w;
        if (lo%w || lo>UINT64_MAX-size) fail("view extent");
        for (int j=0;i>=4 && size && j<i;j++) {
            if (arg[j] && lo<frame.bounds[j][1] && frame.bounds[j][0]<lo+size) fail("edit overlap");
        }
        arg[i]=size;
        frame.bounds[i][0]=lo;
        frame.bounds[i][1]=lo+size;
    }
    arg[6]=v[6];
#ifdef LOCAL_ENTRY
    #undef frame
    #undef arg
    if (check_local(&local,sizes)>=0 || demand<1 || demand>STATIC_LIMIT) fail("entry refused");
    if (observe) {
        // Build the independent witness only during the untimed checks.
        for (int i=0;i<6;i++) {
            frame.bounds[i][0]=(uintptr_t)ptr[i];
            frame.bounds[i][1]=frame.bounds[i][0]+sizes[i];
        }
        memcpy(arg,sizes,sizeof sizes);
        bind_frame();
        __int128 original=demand;
        if (entry()>=0 || original!=demand) fail("entry charge changed");
    }
#else
    bind_frame();
    if (entry()>=0 || demand<1 || demand>STATIC_LIMIT) fail("entry refused");
#endif
#ifdef DIRECT
    return physical(v,ptr,observe);
#else
    if (laser_trial(&frame,0,NULL)) fail("machine status");
    return frame.reg[10][0];
#endif
}

// @ref LLP 0046.044.008#revision — the checked producer calls
// this site through the same typed slice ABI. The generated private
// method takes the same disjointness checks as the checked caller.
#ifdef writer_route
static int route;
int writer_route(void) { return route; }
#endif
#ifdef LASER_WRITER_METHOD
extern uint32_t LASER_WRITER_METHOD(LaserSliceU32, LaserSliceU32, LaserSliceU64,
        LaserSliceU64, LaserMutSliceU64, LaserMutSliceU64, uint64_t, uint64_t *);
extern uint32_t LASER_WRITER_SCAN(LaserSliceU32, LaserSliceU32, LaserSliceU64,
        LaserSliceU64, LaserMutSliceU64, LaserMutSliceU64, uint64_t, uint64_t *);
#endif

// Calls come from Rust's generated checked slice wrapper. Each
// invocation is synchronous, on the one thread running the benchmark.
static inline uint32_t measure(int quick,LaserSliceU32 g,LaserSliceU32 e,LaserSliceU64 d,LaserSliceU64 u,
                          LaserMutSliceU64 x,LaserMutSliceU64 y,uint64_t p,uint64_t *out) {
    void *views[]={(void*)g.ptr,(void*)e.ptr,(void*)d.ptr,(void*)u.ptr,x.ptr,y.ptr,NULL};
    uint64_t values[]={g.len,e.len,d.len,u.len,x.len,y.len,p};
    for (int i=0;i<6;i++) {
        lengths[i]=values[i];
        roots[i]=views[i];
    }
    budget=p;
    called=0;
#ifdef writer_route
    if (observe) route=quick;
#endif
    uint32_t status;
#ifdef LASER_WRITER_METHOD
    if (quick==1) status=LASER_WRITER_SCAN(g,e,d,u,x,y,p,out);
    else if (quick==3) status=LASER_WRITER_METHOD(g,e,d,u,x,y,p,out);
    else
#endif
#ifdef LOCAL_ENTRY
    if (quick==2) status=wide_outer(values,views,out);
    else
#endif
    status=quick ? laser_quick(values,views,out) : laser_outer(values,views,out);
#ifdef LASER_WRITER_METHOD
    // Four malformed fixtures pass graph validation but have short
    // side columns. Both K entries must return ALL before the leaf.
    uint32_t needed=g.len;
#ifdef LASER_PACKED
    needed/=4;
#endif
    int expected=d.len==needed && u.len==needed && x.len==needed && y.len==needed;
    if (called!=expected || (!expected && (status || *out!=UINT64_MAX)))
        fail("writer call count or refusal");
#else
    if (!called) fail("bypassed solver");
#endif
    return status;
}

uint32_t measured_limited(LaserSliceU32 g,LaserSliceU32 e,LaserSliceU64 d,LaserSliceU64 u,
                          LaserMutSliceU64 x,LaserMutSliceU64 y,uint64_t p,uint64_t *out) {
    return measure(0,g,e,d,u,x,y,p,out);
}
uint32_t measured_quick(LaserSliceU32 g,LaserSliceU32 e,LaserSliceU64 d,LaserSliceU64 u,
                        LaserMutSliceU64 x,LaserMutSliceU64 y,uint64_t p,uint64_t *out) {
    return measure(1,g,e,d,u,x,y,p,out);
}
#ifdef LOCAL_ENTRY
uint32_t wide_quick(LaserSliceU32 g,LaserSliceU32 e,LaserSliceU64 d,LaserSliceU64 u,
                    LaserMutSliceU64 x,LaserMutSliceU64 y,uint64_t p,uint64_t *out) {
    return measure(2,g,e,d,u,x,y,p,out);
}
#endif
#ifdef LASER_WRITER_CALL
uint32_t LASER_WRITER_CALL(LaserSliceU32 g,LaserSliceU32 e,LaserSliceU64 d,LaserSliceU64 u,
                           LaserMutSliceU64 x,LaserMutSliceU64 y,uint64_t p,uint64_t *out) {
    return measure(3,g,e,d,u,x,y,p,out);
}
#endif
