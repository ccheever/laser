// Optimized-lowering control for wasmi; this is C, not compiled Fire.
#include <stdint.h>
#ifndef VERSION
#define VERSION 1
#endif
__attribute__((import_module("host"), import_name("cap")))
extern int32_t cap(int32_t value, int32_t count);
static int32_t state[64];
int32_t state_ptr(void) { return (int32_t)(uintptr_t)state; }
int32_t add(int32_t a, int32_t b) {
    int32_t result;
    if (__builtin_add_overflow(a,b,&result)) __builtin_trap();
    return result;
}
int32_t mul(int32_t a, int32_t b) {
    int32_t result;
    if (__builtin_mul_overflow(a,b,&result)) __builtin_trap();
    return result;
}
int32_t oob(void) { return *(volatile int32_t *)(uintptr_t)131072; }
static int32_t run(int kind, int32_t seed, int32_t n) {
    int32_t x=seed&65535, acc=0;
    for(int32_t i=0;i<n;i=add(i,1)) {
        x=(mul(x,33)^i)&65535;
        x=add(x,(x&1)?17:3)&65535;
        int32_t value=x;
        if(kind==1) {
            int32_t index=i&63;
            value=add(add(state[index],x),VERSION)&65535;
            state[index]=value;
            value=cap(value,1);
        } else if(kind==2) value=cap(x,1);
        acc=add(acc,value)&1073741823;
    }
    return kind==3 ? cap(acc,n) : acc;
}
int32_t kernel(int32_t seed,int32_t n) { return run(0,seed,n); }
int32_t reducer(int32_t seed,int32_t n) { return run(1,seed,n); }
int32_t heavy(int32_t seed,int32_t n) { return run(2,seed,n); }
int32_t batch(int32_t seed,int32_t n) { return run(3,seed,n); }
