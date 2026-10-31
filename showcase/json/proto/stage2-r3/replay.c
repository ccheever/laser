// [inferred] Host diagnostic only: replay exactly the leaf calls of one successful parse.
// The matching empty-call replay estimates descriptor traversal/call overhead.
#include "stage2.h"
extern size_t json_string_scan(const uint8_t *, size_t, size_t, uint8_t *);
__attribute__((noinline)) static size_t empty_scan(const uint8_t *src, size_t pos,
                                                 size_t limit, uint8_t *dst) {
  // Compiler-only opacity; no instructions are executed for this host benchmark barrier.
  __asm__ volatile("" : "+r"(pos) : "r"(src), "r"(limit), "r"(dst) : "memory");
  return pos;
}
size_t json_r3_replay_leaf(const uint8_t *src, const struct json_r3_leaf_call *calls,
                           size_t count, uint8_t *bytes, bool empty) {
  size_t sum=0;
  if(empty) {
    for(size_t i=0;i<count;i++)
      sum+=empty_scan(src,calls[i].pos,calls[i].limit,bytes+calls[i].offset);
  } else {
    for(size_t i=0;i<count;i++)
      sum+=json_string_scan(src,calls[i].pos,calls[i].limit,bytes+calls[i].offset);
  }
  return sum;
}
