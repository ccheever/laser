// @ref LLP 0046.044.004#comparison-design — fixed private benchmark.
// Appended to the checked driver's prefix through bind_frame(). Only
// this caller forwards the first six arguments in this exact order.
#include "laser_rt.h"
extern uint32_t laser_outer(const uint64_t *,void *const *,uint64_t *);
extern uint32_t laser_quick(const uint64_t *,void *const *,uint64_t *);
static uint64_t lengths[6], budget;
static const void *roots[6];
static int ready, called;
void prepare_image(void) {
    linked();
    ready=1;
}

uint64_t laser_inner(const uint64_t *v,const void *const *ptr) {
    if (!ready || called || v[6]>budget) fail("unexpected call");
    called=1;
    for (int i=0;i<6;i++) {
        if (ptr[i]!=roots[i] || v[i]!=lengths[i]) fail("unexpected loan");
        uint64_t w=i<2?4:8;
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
    bind_frame();
    if (entry()>=0 || demand<1 || demand>STATIC_LIMIT) fail("entry refused");
    if (laser_trial(&frame,0,NULL)) fail("machine status");
    return frame.reg[10][0];
}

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
    uint32_t status=quick ? laser_quick(values,views,out) : laser_outer(values,views,out);
    if (!called) fail("bypassed solver");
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
