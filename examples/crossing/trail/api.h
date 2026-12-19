// @ref LLP 0046.048#trail-rehearsal — fixed public ABI, independent layouts.
#include <assert.h>
#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
typedef uint32_t U;
typedef uint64_t W;
typedef struct { const U *ptr; U len; } Read;
typedef struct { U *ptr; U len; } Edit;
typedef U Feed(Read, Edit, U, W *);
typedef U Fare(Read, U, U *);
typedef struct { const char *name; Feed *feed; Fare *fare; } Arm;
#define ENTRY(a) extern Feed a##_feed; extern Fare a##_fare
#define ARM(a) {#a, a##_feed, a##_fare}
ENTRY(elm);
ENTRY(rain);
ENTRY(gale);
ENTRY(gold);
static const Arm arms[] = {ARM(elm), ARM(rain), ARM(gale), ARM(gold),
    {"repeat",elm_feed,elm_fare}, {"extra",elm_feed,elm_fare}};
enum { MAX = 1048576 };
void check(void);
