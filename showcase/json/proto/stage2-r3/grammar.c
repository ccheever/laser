// [inferred] J6 diagnostic: grouped transitions with structured loops, never per-token dispatch.
// @ref LLP 0002.003.002#5-round-2-and-the-second-panel — measured before port/proof
#include "stage2.h"
extern size_t json_string_scan(const uint8_t *, size_t, size_t, uint8_t *);
#include "number.h"
#include "string.h"

enum { R3_DONE=0, R3_ARRAY=1, R3_OBJECT=2, R3_SCALAR=3, R3_ERROR=4 };

__attribute__((always_inline)) static inline bool r3_primitive(const uint8_t *s, size_t pos, size_t limit,
                          uint64_t *tape, uint8_t *bytes,
                          struct json_r3_float *floats, struct json_r3_counts *out) {
  uint8_t c=s[pos];
  if(c=='"') return r3_string(s,pos,limit,tape,bytes,out);
  if(c=='-' || r3_digit(c)) return r3_number(s,pos,limit,tape,floats,out);
  size_t end=0; uint64_t tag=0;
  if(c=='t' && limit-pos>=4) {
    if(s[pos+1]=='r' && s[pos+2]=='u' && s[pos+3]=='e') { end=pos+4; tag=10; }
  } else if(c=='f' && limit-pos>=5) {
    if(s[pos+1]=='a' && s[pos+2]=='l' && s[pos+3]=='s' && s[pos+4]=='e') { end=pos+5; tag=11; }
  } else if(c=='n' && limit-pos>=4) {
    if(s[pos+1]=='u' && s[pos+2]=='l' && s[pos+3]=='l') { end=pos+4; tag=12; }
  }
  if(!end || !r3_tail(s,end,limit)) return false;
  tape[out->tape++]=tag;
  return true;
}

// [inferred] Nonempty containers return the loop to enter; empties finish in place.
// No stack access for scalars or empties, but every open still observes the depth limit.
__attribute__((always_inline)) static inline uint8_t r3_value(const uint8_t *s, const uint32_t *idx, size_t count,
                        size_t *k, size_t depth, uint64_t *tape, uint8_t *bytes,
                        struct json_r3_float *floats, struct json_r3_counts *out) {
  if(*k>=count) return R3_ERROR;
  size_t pos=idx[*k], limit=idx[*k+1]; uint8_t c=s[pos];
  (*k)++;
  if(c=='[' || c=='{') {
    if(depth==1024) return R3_ERROR;
    uint8_t mode=c=='['?R3_ARRAY:R3_OBJECT;
    tape[out->tape++]=c=='['?1:3;
    if(*k<count && s[idx[*k]]==(c=='['?']':'}')) {
      (*k)++; tape[out->tape++]=c=='['?2:4; return R3_SCALAR;
    }
    return mode;
  }
  return r3_primitive(s,pos,limit,tape,bytes,floats,out)?R3_SCALAR:R3_ERROR;
}

bool json_stage2_r3(const uint8_t *restrict src, size_t n,
                    const uint32_t *restrict idx, size_t count,
                    uint64_t *restrict tape, uint8_t *restrict bytes,
                    uint8_t *restrict stack, struct json_r3_float *restrict floats,
                    struct json_r3_counts *restrict result) {
  (void)n;
  struct json_r3_counts out={0,0,0};
#ifdef JSON_R3_TRACE
  out.trace=result->trace; out.calls=0;
#endif
  size_t k=0,depth=0;
  uint8_t mode=r3_value(src,idx,count,&k,0,tape,bytes,floats,&out);
  if(mode==R3_ERROR) return false;
  if(mode==R3_SCALAR) { *result=out; return k==count; }
  stack[depth++]=R3_DONE;
  bool resume=false;
  // [inferred] Every back edge consumes at least one index. count+1 also bounds closes.
  size_t turns=0;
  while(mode!=R3_DONE && turns<=count) {
    turns++;
    if(mode==R3_OBJECT) {
      while(k<count && mode==R3_OBJECT) {
        if(!resume) {
          if(src[idx[k]]!='"' || !r3_string(src,idx[k],idx[k+1],tape,bytes,&out)) return false;
          k++;
          if(k>=count || src[idx[k]]!=':') return false;
          k++;
          uint8_t child=r3_value(src,idx,count,&k,depth,tape,bytes,floats,&out);
          if(child==R3_ERROR) return false;
          if(child!=R3_SCALAR) {
            stack[depth++]=R3_OBJECT; mode=child; break;
          }
        }
        resume=false;
        if(k>=count) return false;
        uint8_t sep=src[idx[k++]];
        if(sep=='}') {
          tape[out.tape++]=4; mode=stack[--depth]; resume=true; break;
        }
        if(sep!=',') return false;
      }
    } else {
      while(k<count && mode==R3_ARRAY) {
        if(!resume) {
          uint8_t child=r3_value(src,idx,count,&k,depth,tape,bytes,floats,&out);
          if(child==R3_ERROR) return false;
          if(child!=R3_SCALAR) {
            stack[depth++]=R3_ARRAY; mode=child; break;
          }
        }
        resume=false;
        if(k>=count) return false;
        uint8_t sep=src[idx[k++]];
        if(sep==']') {
          tape[out.tape++]=2; mode=stack[--depth]; resume=true; break;
        }
        if(sep!=',') return false;
      }
    }
    if(k>=count && mode!=R3_DONE) return false;
  }
  *result=out;
  return mode==R3_DONE && depth==0 && k==count;
}
