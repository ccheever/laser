// [inferred] Scalar recognition plus decimal accumulation. No binary floating point.
// @ref LLP 0002.003.002#5-round-2-and-the-second-panel — J6 experiment
#include <string.h>

static bool r3_digit(uint8_t c) { return (uint8_t)(c-'0') <= 9; }
static bool r3_space(uint8_t c) { return c==32 || c==9 || c==10 || c==13; }
static uint8_t r3_at(const uint8_t *s, size_t i, size_t end) { return i<end?s[i]:0; }
static bool r3_tail(const uint8_t *s, size_t i, size_t end) {
  while (i<end) { if (!r3_space(s[i])) return false; i++; }
  return true;
}
// [observed] These are simdjson 5.0.4's Arm64 SWAR operations (MIT notice in ../).
// memcpy spells an unaligned scalar load without C alignment/aliasing undefined behavior.
static uint64_t r3_load8(const uint8_t *p) { uint64_t v; memcpy(&v,p,8); return v; }
static bool r3_eight_digits(uint64_t v) {
  return (((v & UINT64_C(0xf0f0f0f0f0f0f0f0)) |
          (((v+UINT64_C(0x0606060606060606)) & UINT64_C(0xf0f0f0f0f0f0f0f0))>>4))
          == UINT64_C(0x3333333333333333));
}
static uint32_t r3_eight_value(uint64_t v) {
  v=(v & UINT64_C(0x0f0f0f0f0f0f0f0f))*2561>>8;
  v=(v & UINT64_C(0x00ff00ff00ff00ff))*6553601>>16;
  return (uint32_t)((v & UINT64_C(0x0000ffff0000ffff))*UINT64_C(42949672960001)>>32);
}
static const uint8_t r3_overflow[] = "179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497792";

// [inferred] The only second digit walk is the exact overflow-midpoint slow path.
static bool r3_below_midpoint(const uint8_t *s, size_t first, size_t exp_at) {
  size_t i=first;
  for (size_t j=0;j<309;j++) {
    if(i<exp_at && s[i]=='.') i++;
    uint8_t d=i<exp_at?s[i++]:'0';
    if(d!=r3_overflow[j]) return d<r3_overflow[j];
  }
  return false;
}

struct r3_digits { uint64_t w; size_t significant, first; };
// [inferred] w is always the first min(significant,19) significant digits.
// The count includes omitted digits, so q can account for them without a rescan.
__attribute__((always_inline)) static inline size_t r3_digit_run(const uint8_t *s, size_t i, size_t limit,
                           struct r3_digits *a) {
  if(a->significant==0) {
    while(i<limit && s[i]=='0') i++;
    if(i<limit && r3_digit(s[i])) a->first=i;
  }
  while (a->significant<=11 && limit-i>=8 && r3_eight_digits(r3_load8(s+i))) {
    a->w=a->w*100000000+r3_eight_value(r3_load8(s+i));
    a->significant+=8; i+=8;
  }
  while (a->significant<19 && i<limit && r3_digit(s[i])) {
    a->w=a->w*10+s[i]-'0'; a->significant++; i++;
  }
  while (limit-i>=8 && r3_eight_digits(r3_load8(s+i))) { a->significant+=8; i+=8; }
  while (i<limit && r3_digit(s[i])) { a->significant++; i++; }
  return i;
}

static bool r3_number(const uint8_t *s, size_t pos, size_t limit,
                      uint64_t *tape, struct json_r3_float *floats,
                      struct json_r3_counts *out) {
  bool negative=s[pos]=='-';
  size_t start=pos+negative, i=start;
  struct r3_digits a={0,0,limit};
  if (r3_at(s,i,limit)=='0') { i++; }
  else {
    if (r3_at(s,i,limit)<'1' || r3_at(s,i,limit)>'9') return false;
    i=r3_digit_run(s,i,limit,&a);
  }
  size_t before=i-start, fraction=0;
  bool floating=false;
  if (r3_at(s,i,limit)=='.') {
    floating=true; i++; size_t first=i;
    i=r3_digit_run(s,i,limit,&a);
    fraction=i-first;
    if (!fraction) return false;
  }
  size_t exp_at=i;
  int64_t explicit_exp=0;
  if (r3_at(s,i,limit)=='e' || r3_at(s,i,limit)=='E') {
    floating=true; i++; bool neg_exp=r3_at(s,i,limit)=='-';
    if (neg_exp || r3_at(s,i,limit)=='+') i++;
    size_t first=i;
    while (i<limit && r3_digit(s[i])) {
      if (explicit_exp<1000000000) {
        explicit_exp=explicit_exp*10+s[i]-'0';
        if(explicit_exp>1000000000) explicit_exp=1000000000;
      }
      i++;
    }
    if(i==first) return false;
    if(neg_exp) explicit_exp=-explicit_exp;
  }
  if(!r3_tail(s,i,limit)) return false;
  uint64_t w=a.w;
  if(!floating) {
    if(before>20) return false;
    if(before==20) {
      // [inferred] The first 19 digits fit u64; compare before appending digit 20.
      if(w>UINT64_MAX/10 || (w==UINT64_MAX/10 && s[start+19]>'5')) return false;
      w=w*10+s[start+19]-'0';
    }
    if(negative && (before>19 || w>UINT64_C(9223372036854775808))) return false;
    tape[out->tape++]=negative || w<=INT64_MAX?7:8;
    tape[out->tape++]=negative?UINT64_C(0)-w:w;
    return true;
  }
  int64_t order=(int64_t)a.significant+explicit_exp-(int64_t)fraction;
  if(a.significant && (order>309 || (order==309 && !r3_below_midpoint(s,a.first,exp_at)))) return false;
  bool truncated=a.significant>19;
  size_t omitted=truncated?a.significant-19:0;
  int32_t q=(int32_t)(explicit_exp-(int64_t)fraction+(int64_t)omitted);
  tape[out->tape++]=9;
  uint32_t target=(uint32_t)out->tape;
  tape[out->tape++]=0;
  floats[out->floats++]=(struct json_r3_float){w, pos | (uint64_t)i<<32, q,
                                            target<<2 | (uint32_t)truncated<<1 | negative};
  return true;
}
