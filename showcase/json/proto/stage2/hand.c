// [inferred] Diagnostic only: direct C transcription of the round-1 algorithm/tape.
// No producer safety checks. Grammar/range refusals and the fixed leaf are retained.
#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>
extern size_t json_string_scan(const uint8_t *, size_t, size_t, uint8_t *);
struct stage2_counts { size_t tape, strings; };
static bool space(uint8_t c) { return c==32 || c==9 || c==10 || c==13; }
static bool digit(uint8_t c) { return c>=48 && c<=57; }
static uint8_t at(const uint8_t *s, size_t i, size_t limit) { return i<limit?s[i]:0; }
static bool tail(const uint8_t *s,size_t i,size_t limit) {
  while(i<limit) if(!space(s[i++])) return false;
  return true;
}
static const uint8_t overflow[] = "179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497792";
static size_t number(const uint8_t *s,size_t pos,size_t limit) {
  bool negative=s[pos]=='-'; size_t start=pos+negative,i=start,first=limit,leading=0;
  if(at(s,i,limit)=='0') { i++; leading=1; }
  else {
    if(at(s,i,limit)<'1' || at(s,i,limit)>'9') return 0;
    first=i; while(i<limit && digit(s[i])) i++;
  }
  size_t before=i-start; bool floating=false;
  if(at(s,i,limit)=='.') {
    floating=true; i++; if(!digit(at(s,i,limit))) return 0;
    while(i<limit && digit(s[i])) {
      if(first==limit) { if(s[i]=='0') leading++; else first=i; } i++;
    }
  }
  size_t exp_at=i,exponent=0; bool exp_negative=false;
  if(at(s,i,limit)=='e' || at(s,i,limit)=='E') {
    floating=true; i++; exp_negative=at(s,i,limit)=='-';
    if(at(s,i,limit)=='+' || exp_negative) i++;
    if(!digit(at(s,i,limit))) return 0;
    while(i<limit && digit(s[i])) {
      if(exponent<1000000000) {
        exponent=exponent*10+s[i]-'0'; if(exponent>1000000000) exponent=1000000000;
      } i++;
    }
  }
  size_t end=i; if(!tail(s,end,limit)) return 0;
  if(!floating) {
    size_t digits=end-start,maxdigits=negative?19:20;
    if(digits<maxdigits) return end;
    if(digits>maxdigits) return 0;
    const uint8_t *bound=(const uint8_t *)(negative?"9223372036854775808":"18446744073709551615");
    for(size_t j=0;j<maxdigits;j++) if(s[start+j]!=bound[j]) return s[start+j]<bound[j]?end:0;
    return end;
  }
  if(first==limit) return end;
  size_t lhs=before+(exp_negative?0:exponent),rhs=leading+309+(exp_negative?exponent:0);
  if(lhs!=rhs) return lhs<rhs?end:0;
  size_t k=first;
  for(size_t j=0;j<309;j++) {
    if(k<exp_at && s[k]=='.') k++;
    uint8_t d=k<exp_at?s[k]:'0'; if(d!=overflow[j]) return d<overflow[j]?end:0; k++;
  }
  return 0;
}
static size_t hex4(const uint8_t *s,size_t pos,size_t limit) {
  if(limit-pos<4) return 2000000;
  size_t v=0;
  for(size_t j=0;j<4;j++) {
    uint8_t c=s[pos+j]; size_t d;
    if(c>='0' && c<='9') d=c-'0';
    else if(c>='a' && c<='f') d=c-'a'+10;
    else if(c>='A' && c<='F') d=c-'A'+10;
    else return 2000000;
    v=v*16+d;
  }
  return v;
}
static bool string(const uint8_t *s,size_t pos,size_t limit,uint64_t *tape,uint8_t *bytes,struct stage2_counts *out) {
  size_t start=out->strings,i=pos+1;
  while(i<limit) {
    size_t end=json_string_scan(s,i,limit,bytes+out->strings);
    out->strings+=end-i; i=end; if(i==limit) return false;
    uint8_t c=s[i++];
    if(c=='"') {
      if(!tail(s,i,limit)) return false;
      tape[out->tape++]=5 | (uint64_t)start<<8 | (uint64_t)(out->strings-start)<<36;
      return true;
    }
    if(c!='\\' || i==limit) return false;
    uint8_t e=s[i++];
    if(e=='"' || e=='\\' || e=='/') bytes[out->strings++]=e;
    else if(e=='b') bytes[out->strings++]=8;
    else if(e=='f') bytes[out->strings++]=12;
    else if(e=='n') bytes[out->strings++]=10;
    else if(e=='r') bytes[out->strings++]=13;
    else if(e=='t') bytes[out->strings++]=9;
    else if(e=='u') {
      size_t cp=hex4(s,i,limit); if(cp==2000000) return false; i+=4;
      if(cp>=55296 && cp<=56319) {
        if(limit-i<6 || s[i]!='\\' || s[i+1]!='u') return false;
        size_t low=hex4(s,i+2,limit); if(low<56320 || low>57343) return false;
        i+=6; cp=65536+(cp-55296)*1024+low-56320;
      } else if(cp>=56320 && cp<=57343) return false;
      if(cp<128) bytes[out->strings++]=cp;
      else {
        if(cp<2048) bytes[out->strings++]=192+(cp>>6);
        else {
          if(cp<65536) bytes[out->strings++]=224+(cp>>12);
          else { bytes[out->strings++]=240+(cp>>18); bytes[out->strings++]=128+((cp>>12)&63); }
          bytes[out->strings++]=128+((cp>>6)&63);
        }
        bytes[out->strings++]=128+(cp&63);
      }
    } else return false;
  }
  return false;
}
bool json_stage2_hand(const uint8_t *restrict src,size_t n,uint32_t *restrict indexes,size_t count,
                      uint64_t *restrict tape,uint8_t *restrict bytes,uint8_t *restrict stack,struct stage2_counts *result) {
  (void)n; struct stage2_counts state={0,0}; struct stage2_counts *out=&state; uint8_t mode=0; size_t depth=0,k=0;
  while(k<count) {
    size_t pos=indexes[k],limit=indexes[k+1]; uint8_t c=src[pos]; k++;
    if(mode==1) { *result=state; return false; }
    if(mode==7) { if(c!=':') { *result=state; return false; } mode=8; continue; }
    if(mode==4 || mode==9) {
      if(c==',') { mode=mode==4?3:6; continue; }
      if(c!=(mode==4?']':'}')) { *result=state; return false; }
    }
    if(((mode==2 || mode==4) && c==']') || ((mode==5 || mode==9) && c=='}')) {
      tape[out->tape++]=c==']'?2:4; mode=stack[--depth]; continue;
    }
    if(mode==4 || mode==9) { *result=state; return false; }
    if(mode==5 || mode==6) {
      if(c!='"' || !string(src,pos,limit,tape,bytes,out)) { *result=state; return false; }
      mode=7; continue;
    }
    uint8_t after=mode==0?1:mode==8?9:4;
    if(c=='[' || c=='{') {
      if(depth==1024) { *result=state; return false; }
      stack[depth++]=after; tape[out->tape++]=c=='['?1:3; mode=c=='['?2:5; continue;
    }
    mode=after;
    if(c=='"') { if(!string(src,pos,limit,tape,bytes,out)) { *result=state; return false; } }
    else if(c=='-' || digit(c)) {
      size_t end=number(src,pos,limit); if(!end) { *result=state; return false; }
      tape[out->tape++]=6; tape[out->tape++]=pos | (uint64_t)end<<32;
    } else {
      size_t end=0; uint64_t tag=0;
      if(c=='t' && limit-pos>=4) { if(src[pos+1]=='r' && src[pos+2]=='u' && src[pos+3]=='e') { end=pos+4; tag=10; } }
      else if(c=='f' && limit-pos>=5) { if(src[pos+1]=='a' && src[pos+2]=='l' && src[pos+3]=='s' && src[pos+4]=='e') { end=pos+5; tag=11; } }
      else if(c=='n' && limit-pos>=4) { if(src[pos+1]=='u' && src[pos+2]=='l' && src[pos+3]=='l') { end=pos+4; tag=12; } }
      if(!end || !tail(src,end,limit)) { *result=state; return false; }
      tape[out->tape++]=tag;
    }
  }
  *result=state;
  return mode==1 && depth==0 && count!=0;
}
