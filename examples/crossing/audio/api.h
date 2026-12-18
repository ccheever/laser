// @ref LLP 0049.016#decision-before-measurement — one public interface.
#include "native/history.h"
#include <assert.h>
#include <stddef.h>
#include <string.h>
typedef uint32_t U;
typedef uint64_t Wide;
typedef LaserSliceU32 Read;
typedef LaserMutSliceU32 Write;
typedef U Clear(Write, U *);
typedef U Push(Read, Write, U, U, U *);
typedef U Peek(Read, U, U, Wide *);
typedef struct { const char *name; Clear *clear; Push *push; Peek *peek; } Arm;
extern Clear natural_clear, tuned_clear, loop_clear, expert_clear;
extern Push natural_push, tuned_push, loop_push, expert_push;
extern Peek natural_peek, tuned_peek, loop_peek, expert_peek;

enum { MAX_CAP=65536, MAX_LIMIT=16777216, SPACE=MAX_CAP+96 };
#ifdef ALTERNATE
extern Clear willow_clear;
extern Push willow_push;
extern Peek willow_peek;
#endif
static const Arm arms[] = {
    {"reed",reed_clear,reed_push,reed_peek},
    {"natural",natural_clear,natural_push,natural_peek},
    {"tuned",tuned_clear,tuned_push,tuned_peek},
#ifdef ALTERNATE
    {"willow",willow_clear,willow_push,willow_peek},
#else
    {"loop",loop_clear,loop_push,loop_peek},
#endif
    {"expert",expert_clear,expert_push,expert_peek},
    {"repeat",reed_clear,reed_push,reed_peek}
};
enum { COUNT=sizeof arms/sizeof *arms };
void check(void);
