// [inferred] Directed-test bridge, outside the parsing/rounding call closure.
#include "stage2.h"
#include "number.h"
size_t json_r3_test_digits(const uint8_t *src, size_t length, uint64_t *w, size_t *digits) {
  struct r3_digits a={0,0,length};
  size_t end=r3_digit_run(src,0,length,&a);
  *w=a.w; *digits=a.significant;
  return end;
}
