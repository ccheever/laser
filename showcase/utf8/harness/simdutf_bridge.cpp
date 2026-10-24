// @ref LLP 0002.003#36-benchmark-discipline — unmodified simdutf with its runtime dispatch
#include "simdutf.h"
#include <string>
extern "C" bool utf8_simdutf(const unsigned char *src, size_t n) {
  return simdutf::validate_utf8(reinterpret_cast<const char *>(src), n);
}
extern "C" bool utf8_simdutf_errors(const unsigned char *src, size_t n, size_t *consumed) {
  const auto result = simdutf::validate_utf8_with_errors(reinterpret_cast<const char *>(src), n);
  *consumed = result.count;
  return result.error == simdutf::SUCCESS;
}
extern "C" const char *utf8_simdutf_implementation() {
  // [inferred] Force first-call dispatch outside the timed region.
  const bool dispatched = simdutf::validate_utf8("", 0);
  (void)dispatched;
  static const std::string name(simdutf::get_active_implementation()->name());
  return name.c_str();
}
