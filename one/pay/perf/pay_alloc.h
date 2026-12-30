/* Separate untimed instrumentation of generated C; not a runtime benchmark arm. */
#include <stdlib.h>
#include <stdint.h>
#include <malloc/malloc.h>
static uint64_t pay_n[6]; /* allocate, reallocate, free, live, peak, requested bytes */
static void pay_add(void *p) { if(p){pay_n[3]+=malloc_size(p);if(pay_n[3]>pay_n[4])pay_n[4]=pay_n[3];} }
static void *pay_malloc(size_t n) { void *p=malloc(n);pay_n[0]++;pay_n[5]+=n;pay_add(p);return p; }
static void *pay_calloc(size_t n,size_t s) { void *p=calloc(n,s);pay_n[0]++;pay_n[5]+=n*s;pay_add(p);return p; }
static void *pay_realloc(void *p,size_t n) { size_t old=p?malloc_size(p):0;void *q=realloc(p,n);pay_n[1]++;pay_n[5]+=n;if(q||!n){pay_n[3]-=old;pay_add(q);}return q; }
static void pay_free(void *p) { if(p){pay_n[3]-=malloc_size(p);pay_n[2]++;}free(p); }
__attribute__((visibility("default"))) void pay_reset(void) { uint64_t live=pay_n[3];for(int i=0;i<6;i++)pay_n[i]=0;pay_n[3]=pay_n[4]=live; }
__attribute__((visibility("default"))) uint64_t pay_counter(uint32_t i) { return i<6?pay_n[i]:0; }
#define malloc pay_malloc
#define calloc pay_calloc
#define realloc pay_realloc
#define free pay_free
