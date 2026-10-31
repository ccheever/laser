// [inferred] Pinned internal stage API, plus eager DOM parsing without a timed projection walk.
// @ref LLP 0002.003#36-benchmark-discipline — dispatch and allocation before timing
#include "simdjson.h"
#include <cstring>
#include <memory>
#include <new>

static_assert(simdjson::SIMDJSON_PADDING == 64, "padding contract changed");
struct json_event { size_t kind, a, b; };
struct json_counts { size_t indexes, tape, strings; };
struct json_context {
  std::unique_ptr<simdjson::internal::dom_parser_implementation> impl;
  simdjson::dom::document doc;
  simdjson::ondemand::parser ondemand;
  simdjson::error_code error{simdjson::SUCCESS};
};

extern "C" void *json_simd_new(size_t capacity) {
  auto c = std::make_unique<json_context>();
  // Force runtime dispatch before acquiring the implementation pointer.
  bool dispatched = simdjson::validate_utf8("", 0);
  if (!dispatched) return nullptr;
  // A root container uses one of simdjson's depth slots; the contract allows 1024 containers.
  if (simdjson::get_active_implementation()->create_dom_parser_implementation(capacity+1, 1025, c->impl)
      || c->doc.allocate(capacity+1) || c->ondemand.allocate(capacity+1, 1025)) return nullptr;
  return c.release();
}
extern "C" void json_simd_free(void *ptr) { delete static_cast<json_context *>(ptr); }
extern "C" const char *json_simd_name() {
  (void)simdjson::validate_utf8("", 0);
  static const std::string name = simdjson::get_active_implementation()->name();
  return name.c_str();
}

// [inferred] A candidate full-validation route: On-Demand must visit every key and value.
// Merely iterate(), raw_json(), or skipping containers is not complete validation.
template<class Value> static simdjson::error_code validate_all(Value &v, size_t depth) {
  using namespace simdjson;
  ondemand::json_type type;
  if (auto error = v.type().get(type)) return error;
  switch (type) {
    case ondemand::json_type::array: {
      if (depth == 1024) return DEPTH_ERROR;
      ondemand::array array;
      if (auto error = v.get_array().get(array)) return error;
      for (auto result : array) {
        ondemand::value child;
        if (auto error = std::move(result).get(child)) return error;
        if (auto error = validate_all(child, depth+1)) return error;
      }
      return SUCCESS;
    }
    case ondemand::json_type::object: {
      if (depth == 1024) return DEPTH_ERROR;
      ondemand::object object;
      if (auto error = v.get_object().get(object)) return error;
      for (auto result : object) {
        ondemand::field field;
        if (auto error = std::move(result).get(field)) return error;
        std::string_view key;
        if (auto error = field.unescaped_key().get(key)) return error;
        if (auto error = validate_all(field.value(), depth+1)) return error;
      }
      return SUCCESS;
    }
    case ondemand::json_type::string: { std::string_view s; return v.get_string().get(s); }
    case ondemand::json_type::number: { ondemand::number number; return v.get_number().get(number); }
    case ondemand::json_type::boolean: { bool b; return v.get_bool().get(b); }
    case ondemand::json_type::null: {
      bool b; if (auto error = v.is_null().get(b)) return error; return b ? SUCCESS : TAPE_ERROR;
    }
    default: return TAPE_ERROR;
  }
}
extern "C" int json_simd_run(void *ptr, const uint8_t *src, size_t n, size_t tier, size_t stage) {
  auto &c = *static_cast<json_context *>(ptr);
  if (stage == 3) {
    if (n >= 3 && src[0] == 0xef && src[1] == 0xbb && src[2] == 0xbf) {
      c.error = simdjson::TAPE_ERROR;
      return false;
    }
    simdjson::ondemand::document document;
    c.error = c.ondemand.iterate(src, n, n+simdjson::SIMDJSON_PADDING).get(document);
    if (c.error == simdjson::SUCCESS) c.error = validate_all(document, 0);
    if (c.error == simdjson::SUCCESS && !document.at_end()) c.error = simdjson::TRAILING_CONTENT;
  } else if (stage == 2) {
    c.impl->next_structural_index = 0;
    c.error = c.impl->stage2(c.doc);
  } else if (tier == 2 || stage == 1) {
    c.error = c.impl->stage1(src, n, simdjson::stage1_mode::regular);
  } else {
    c.error = c.impl->parse(src, n, c.doc);
  }
  return c.error == simdjson::SUCCESS;
}
extern "C" const char *json_simd_error(void *ptr) {
  return simdjson::error_message(static_cast<json_context *>(ptr)->error);
}

// Projection is intentionally outside timing. Preserve member order and duplicate keys.
static void project(simdjson::dom::element e, json_event *tape, uint8_t *strings, json_counts &count) {
  auto emit = [&](size_t kind, size_t a=0, size_t b=0) { tape[count.tape++] = {kind,a,b}; };
  auto text = [&](std::string_view s) {
    std::memcpy(strings+count.strings, s.data(), s.size());
    emit(5, count.strings, s.size()); count.strings += s.size();
  };
  switch (e.type()) {
    case simdjson::dom::element_type::ARRAY:
      emit(1); for (auto child : e.get_array().value()) project(child, tape, strings, count); emit(2); break;
    case simdjson::dom::element_type::OBJECT:
      emit(3);
      for (auto field : e.get_object().value()) { text(field.key); project(field.value, tape, strings, count); }
      emit(4); break;
    case simdjson::dom::element_type::STRING: text(e.get_string().value()); break;
    case simdjson::dom::element_type::INT64: emit(7, static_cast<size_t>(e.get_int64().value())); break;
    case simdjson::dom::element_type::UINT64: emit(8, static_cast<size_t>(e.get_uint64().value())); break;
    case simdjson::dom::element_type::DOUBLE: {
      double d = e.get_double().value(); uint64_t bits; std::memcpy(&bits, &d, sizeof(bits)); emit(9, bits); break;
    }
    case simdjson::dom::element_type::BOOL: emit(e.get_bool().value() ? 10 : 11); break;
    case simdjson::dom::element_type::NULL_VALUE: emit(12); break;
    case simdjson::dom::element_type::BIGINT: std::abort();
  }
}
extern "C" json_counts json_simd_project(void *ptr, size_t tier, uint32_t *indexes,
                                        json_event *tape, uint8_t *strings) {
  auto &c = *static_cast<json_context *>(ptr);
  json_counts count{0,0,0};
  if (c.error != simdjson::SUCCESS) return count;
  if (tier == 2) {
    count.indexes = c.impl->n_structural_indexes;
    std::memcpy(indexes, c.impl->structural_indexes.get(), sizeof(uint32_t)*count.indexes);
  } else if (tier == 3) { project(c.doc.root(), tape, strings, count); }
  return count;
}

// [observed] Named host conversion option: simdjson 5.0.4's bounded decimal converter.
// Called only by the pass over returned spans, never from the Laser grammar.
extern "C" double json_simd_decimal(const uint8_t *src, size_t n) {
  return simdjson::internal::from_chars(reinterpret_cast<const char *>(src),
                                       reinterpret_cast<const char *>(src+n));
}

// [inferred] One host call per pass, then the named converter per floating span.
// The span source can alias the destination; each payload is read before replacement.
// Caller supplies only the initialized tape prefix from a successful grammar pass.
extern "C" void json_simd_convert_tape(const uint8_t *src, const uint64_t *spans,
                                      uint64_t *tape, size_t count) {
  for (size_t i=0; i<count;) {
    if (spans[i]!=6) { i++; continue; }
    uint64_t span=spans[i+1];
    const uint8_t *first=src+uint32_t(span), *end=src+(span>>32);
    bool negative=*first=='-';
    const uint8_t *p=first+negative;
    uint64_t magnitude=0;
    while (p<end && *p>='0' && *p<='9') { magnitude=magnitude*10+(*p++-'0'); }
    uint64_t tag, bits;
    if (p!=end) {
      double value=simdjson::internal::from_chars(reinterpret_cast<const char *>(first),
                                                 reinterpret_cast<const char *>(end));
      std::memcpy(&bits,&value,sizeof(bits));
      // Check the same finite postcondition as the Rust host converter.
      if ((bits & UINT64_C(0x7ff0000000000000))==UINT64_C(0x7ff0000000000000)) std::abort();
      tag=9;
    } else {
      tag=negative || magnitude<=INT64_MAX ? 7 : 8;
      bits=negative ? uint64_t(0)-magnitude : magnitude;
    }
    tape[i]=tag; tape[i+1]=bits; i+=2;
  }
}
