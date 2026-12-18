// @ref LLP 0049.019#before-dispatch — one timed ABI, including status and out.
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint32_t U;
typedef uint64_t W;
typedef struct { const U *ptr; U len; } Read;
typedef struct { U *ptr; U len; } Edit;
typedef U Fit(Read,Edit,U,U,W *);
typedef U Hit(Read,U,U,U *);
typedef struct { const char *name; Fit *fit; Hit *hit; } Arm;
enum { MAX = 1048576 };
#define ENTRY(a) extern Fit a##_fit; extern Hit a##_hit
#define ARM(a) {#a,a##_fit,a##_hit}
ENTRY(elm);
ENTRY(rain);
ENTRY(gale);
ENTRY(gold);
static const Arm arms[]={
    ARM(elm), ARM(rain), ARM(gale), ARM(gold),
    {"repeat",elm_fit,elm_hit},{"extra",elm_fit,elm_hit}
};
void check(void);
