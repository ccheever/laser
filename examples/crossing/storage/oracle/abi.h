#ifndef TRIAL_H
#define TRIAL_H
#include <stdint.h>
typedef uint64_t W;
typedef uint32_t N;
W *lease(W words);
void release(W *p);
W idx_init(W *state, N n);
W idx_give(W *dst, W *src);
W idx_drop(W *state);
W idx_feed(W *state, const N *keys, N m, const W *amounts, N k);
W idx_fast(W *state, const N *keys, N m, const W *amounts, N k);
W idx_dump(W *state, W *out, N capacity);
W idx_mix(W a, W b);
W idx_digest(W *state, W seed);
#endif
