// [inferred] Named host boundary: IEEE rounding outside the fragment, inside serial timing.
#include "simdjson.h"
#include "simdjson/internal/fast_float.h"
#include "stage2.h"
#include <cstring>
#include <cstdlib>

static double json_r3_decimal(const uint8_t *src, const json_r3_float &f) {
  namespace ff=simdjson_fast_float;
  bool negative=(f.target_flags&1)!=0;
  double value;
  if((f.target_flags&2)==0) {
    if(ff::clinger_fast_path_impl(f.significand,f.exponent,negative,value)) return value;
    auto am=ff::compute_float<ff::binary_format<double>>(f.exponent,f.significand);
    if(am.power2>=0) {
      ff::to_float(negative,am,value);
      return value;
    }
  }
  // [inferred] Only truncation or an Eisel–Lemire decline permits a spelling rescan.
  const char *first=reinterpret_cast<const char *>(src+uint32_t(f.span));
  const char *end=reinterpret_cast<const char *>(src+(f.span>>32));
  return simdjson::internal::from_chars(first,end);
}

extern "C" void json_r3_convert(const uint8_t *src, const json_r3_float *floats,
                                size_t count, uint64_t *tape) {
  for(size_t i=0;i<count;i++) {
    double d=json_r3_decimal(src,floats[i]);
    uint64_t bits; std::memcpy(&bits,&d,8);
    if((bits&UINT64_C(0x7ff0000000000000))==UINT64_C(0x7ff0000000000000)) std::abort();
    tape[floats[i].target_flags>>2]=bits;
  }
}
