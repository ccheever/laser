// The part of js.h for WebAssembly, where nothing is there but the text itself: a stop, memory for lists, and what clang calls by name.
// A stop calls out, and whoever is called there throws. That leaves all frames behind, and js_wasm.mjs sets the stack back and gives the lists back.
__attribute__((import_module("laser"), import_name("stop"))) _Noreturn void js_out_(int code);
__attribute__((import_module("laser"), import_name("rem"))) f64 js_rem_(f64 a, f64 b);      // what `%` does in JavaScript
#ifndef JS_FAR
f64 fmod(f64 a, f64 b) { return js_rem_(a, b); }            // clang writes calls to these two by itself
f32 fmodf(f32 a, f32 b) { return (f32)js_rem_(a, b); }      // which is exact: what is left of an f32 by an f32 is one again
#endif
_Noreturn static void js_stop_(int code) { js_out_(code); }

// The engine watches the stack itself and throws when it is full. Then this is where the function is that was called last, and in which C file.
JS_ONE u64 js_deep_at_;
#ifndef UNIT
static inline void js_deep_(int at) { js_deep_at_ = (u32)at; }
JS_DOOR void js_deep(void) { int at = (int)js_deep_at_; js_deep_at_ = 0; if (at) stops(at); }
#else
static inline void js_deep_(int at) { js_deep_at_ = (u64)UNIT << 32 | (u32)at; }
#ifndef JS_FAR
JS_DOOR void js_deep(void) { u64 at = js_deep_at_; js_deep_at_ = 0; if (at) stops_((u32)(at >> 32), (int)at); }
#endif
#endif

JS_ONE JsBlock *js_blocks_, *js_left_, *js_kept_;           // what the call has made, what it gave, and arrays that somebody asked for
#define JS_BLOCKS js_blocks_
#ifdef JS_LISTS                                             // JavaScript may call in while it is called from here, and each call has blocks of its own
#define JS_CALL(value, ...) JsBlock *was_ = js_blocks_; js_blocks_ = 0; JS_DEEP_(__VA_ARGS__) js_blocks_ = was_; return value;
#else
#define JS_CALL(value, ...) JS_DEEP_(__VA_ARGS__) return value;
#endif
#ifdef JS_DEEP
#define JS_DEEP_(...) u64 deep_ = js_deep_at_; js_deep_at_ = 0; __VA_ARGS__ js_deep_at_ = deep_;      // at the end, because a call that has no room on the stack never gets here, and must not find the place of an earlier one
#else
#define JS_DEEP_(...) __VA_ARGS__
#endif

#define JS_OURS (u64)__builtin_wasm_memory_size(0) << 16     // nobody else can ask for pages of this memory
#include "wasm_own.h"
#define JS_MORE(p, n) js_realloc_(p, n)
#define JS_BACK(p) js_back_((JsFree *)(p) - 2)

static void js_free_(void *p);
#ifdef JS_FAR
extern u8 js_out[] __attribute__((aligned(16)));
#else
JS_DOOR void *js_keep(u32 bytes) {                          // for arrays of JavaScript, and for what goes into a call
    JsBlock *b = JS_MORE(0, sizeof *b + (u64)bytes);
    if (!b) return 0;
    b->next = js_kept_, b->back = &js_kept_;
    if (js_kept_) js_kept_->back = &b->next;
    js_kept_ = b;
    return b + 1;
}
JS_DOOR void js_drop(void *p) { js_free_(p); }
JS_DOOR void *js_mark(void) { return js_blocks_; }
JS_DOOR void js_over(JsBlock *was) { while (js_blocks_) { JsBlock *b = js_blocks_; js_blocks_ = b->next; JS_BACK(b); } js_blocks_ = was; js_deep_at_ = 0; }     // after a stop
JS_DOOR u8 js_out[JS_GIVES] __attribute__((aligned(16)));   // what a call gives, unless it is one word

#endif
