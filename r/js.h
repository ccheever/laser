// What a library for JavaScript stands on: a call from there, a way back when the program stops, and memory that outlives a call. See js.py.
// `stops` ends the process, which is right for a program and wrong for a guest. Here it goes back to where the call came in. Only C lies on
// that way, so nobody else's frames are left out, and whatever lists the call has made are given back.
#include <stdio.h>
#include <stdlib.h>
_Noreturn static void js_stop_(int code);
#define STOPPED(code) js_stop_(code)
#define JS_HOST 1
#include "rt.h"
#define JS_DOOR __attribute__((visibility("default")))
// If the program is several C files, the main one has what there is only one of. See units.py.
#ifndef UNIT
#define JS_ONE static
#elif UNIT == 0
#define JS_ONE HIDDEN
#else
#define JS_ONE extern HIDDEN
#define JS_FAR
#endif
typedef struct { u64 v, n; } JsArg;                         // a word, or where something lies, and how many there are
typedef struct JsBlock { struct JsBlock *next, **back; } __attribute__((aligned(16))) JsBlock;   // so what follows lies where `malloc` would have put it

#ifdef __wasm__
#include "js_wasm.h"
#else
#include <pthread.h>
#include <setjmp.h>
typedef struct JsCall { struct JsCall *was; JsBlock *blocks; jmp_buf out; } JsCall;
JS_ONE _Thread_local struct { JsCall *now; JsBlock *left; const char *low; } js_;    // two threads may each have an Ibex
_Noreturn static void js_stop_(int code) { _longjmp(js_.now->out, code); }      // the one without the underscore also saves the signals, which takes long
#define JS_BLOCKS js_.now->blocks
#define js_left_ js_.left
#define JS_MORE(p, n) realloc(p, n)
#define JS_BACK(p) free(p)
__attribute__((cold, noinline)) static void js_over_(JsBlock *b) { while (b) { JsBlock *next = b->next; free(b); b = next; } }
#define JS_CALL(code, ...) JsCall js; js.was = js_.now, js.blocks = 0, js_.now = &js; JS_ROOM() int why = _setjmp(js.out); \
    if (!why) { __VA_ARGS__ why = (int)(code + 0); } js_.now = js.was; if (js.blocks) js_over_(js.blocks); return (u32)why;
#ifndef JS_FAR
JS_DOOR u32 (*js_ask)(u32 which, const JsArg *a, u64 *out);     // whoever loads the library says who asks JavaScript. Not 0 if that has thrown
#endif

// Calls inside of calls until the stack is full would end the process as well. So whoever may call itself looks how much is left.
#ifdef JS_DEEP
__attribute__((cold, noinline)) static void js_room_(void) {
    pthread_t me = pthread_self();
#ifdef __APPLE__
    u64 n = pthread_get_stacksize_np(me);
    const char *low = (const char *)pthread_get_stackaddr_np(me) - n;
#else
    pthread_attr_t a; void *at; size_t n;
    pthread_getattr_np(me, &a), pthread_attr_getstack(&a, &at, &n), pthread_attr_destroy(&a);
    const char *low = at;
#endif
    js_.low = low + (n < 1 << 20 ? n / 2 : 512 << 10);      // the rest is for whatever a function without a circle takes
}
#define JS_ROOM() if (!js_.low) js_room_();
static inline void js_deep_(int at) { if (__builtin_expect((const char *)__builtin_frame_address(0) < js_.low, 0)) stops(at); }
#else
#define JS_ROOM()
#endif
#endif

// Lists that grow. Each block is on the list of its call, so a stop can give all of them back.
static void *js_again_(void *p, u64 bytes) {
    JsBlock *was = p ? (JsBlock *)p - 1 : 0, *b = JS_MORE(was, sizeof *b + bytes);
    if (!b) return 0;
    if (!was) b->next = JS_BLOCKS, b->back = &JS_BLOCKS;
    *b->back = b;
    if (b->next) b->next->back = &b->next;
    return b + 1;
}
static void js_free_(void *p) {
    if (!p) return;
    JsBlock *b = (JsBlock *)p - 1;
    *b->back = b->next;
    if (b->next) b->next->back = b->back;
    JS_BACK(b);
}
static void js_move_(void *p, JsBlock **to) {
    JsBlock *b = (JsBlock *)p - 1;
    *b->back = b->next;
    if (b->next) b->next->back = b->back;
    b->next = *to, b->back = to;
    if (*to) (*to)->back = &b->next;
    *to = b;
}

// Something that JavaScript holds: a value, and all blocks that it owns, with its own among them. So ending it asks nothing of the value, and that also
// works if a stop has left it half changed.
typedef struct { JsBlock *blocks; } __attribute__((aligned(16))) JsOwner;
static inline JsOwner *js_owner_of_(u64 v) { return (JsOwner *)(uintptr_t)v; }
static inline void *js_it_(u64 v) { return js_owner_of_(v) + 1; }
static JsOwner *js_owner_(u64 bytes) {
    JsOwner *o = js_again_(0, sizeof *o + bytes);
    return o ? o->blocks = 0, memset(o + 1, 0, bytes) : 0, o;
}
static inline void js_keep_(u64 v) { while (__builtin_expect(JS_BLOCKS != 0, 0)) js_move_(JS_BLOCKS + 1, &js_owner_of_(v)->blocks); }      // what a call has made and not given back is for the one that it changed
#ifndef JS_FAR
static void js_drop_(JsBlock *b) { while (b) { JsBlock *next = b->next; JS_BACK(b); b = next; } }
JS_DOOR void js_end(uintptr_t v) { js_drop_(js_owner_of_(v)->blocks); }
JS_DOOR void js_done(void) { js_drop_(js_left_), js_left_ = 0; }        // whoever called has read what it was given
JS_DOOR uintptr_t js_new(u32 bytes) {                       // an empty one, for `new` in JavaScript
#ifndef __wasm__
    JsCall js; js.was = js_.now, js.blocks = 0, js_.now = &js;
#endif
    JsOwner *o = js_owner_(bytes);
    if (o) js_move_(o, &o->blocks);
#ifndef __wasm__
    js_.now = js.was;
#endif
    return (uintptr_t)o;
}
// Which of these bytes is neither 0 nor 1, and so no `bool`? All of them, if none is.
JS_DOOR u32 js_odd(const u8 *p, u32 n) {
    u8 all = 0;
    for (u32 i = 0; i < n; i++) all |= p[i];
    if (all > 1) for (u32 i = 0; i < n; i++) if (p[i] > 1) return i;
    return n;
}
#endif

// Objects of Ibex, read where they lie. A field is four bytes: a small whole number, a word like `true`, or where something lies in the heap.
// Before the call the bridge has looked at every field of every object, so there is nothing left to ask here but which of two forms a number has.
typedef const u8 *JsObject;
enum { JS_SMALL = 4, JS_YES = 39, JS_NUMBER = 8 };          // the bridge compares these with Ibex's own
typedef struct { const u8 *cage; const u32_ *at; u64 len; const u32 *fields; } JsLaid;
static inline f64 js_boxed_(const u8 *cage, u32 v) { return *(const f64 *)(cage + (v & ~7u) + JS_NUMBER); }
#define JS_READ(t) static inline t js_read_##t(const u8 *cage, JsObject o, u32 at) { u32 v = *(const u32 *)(o + at); \
    return __builtin_expect((v & 7) == JS_SMALL, 1) ? (t)((i32)v >> 3) : (t)js_boxed_(cage, v); }
JS_READ(u8) JS_READ(u16) JS_READ(u32) JS_READ(i8) JS_READ(i16) JS_READ(i32)
static inline f64 js_read_f64(const u8 *cage, JsObject o, u32 at) {
    u32 v = *(const u32 *)(o + at);
    if ((v & 7) == JS_SMALL) return (f64)((i32)v >> 3);
    f64 x = js_boxed_(cage, v);
    return x == x ? x : NAN_f64;
}
static inline f32 js_read_f32(const u8 *cage, JsObject o, u32 at) { return (f32)js_read_f64(cage, o, at); }
static inline bool js_read_bool(const u8 *cage, JsObject o, u32 at) { return *(const u32 *)(o + at) == JS_YES; }
