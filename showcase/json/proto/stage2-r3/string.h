// [observed] Same escape/surrogate logic and unchanged json_string_scan ABI as round 2.
static size_t r3_hex4(const uint8_t *s,size_t pos,size_t limit) {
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
// [inferred] The stage-1 index exposes any scalar following a closing quote.
// Container loops enforce its separator, so whitespace after strings needs no byte walk.
static bool r3_string_rest(const uint8_t *s,size_t i,size_t limit,size_t start,
                           uint64_t *tape,uint8_t *bytes,struct json_r3_counts *out) {
  while(i<limit) {
    uint8_t c=s[i++];
    if(c=='"') {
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
      size_t cp=r3_hex4(s,i,limit); if(cp==2000000) return false; i+=4;
      if(cp>=55296 && cp<=56319) {
        if(limit-i<6 || s[i]!='\\' || s[i+1]!='u') return false;
        size_t low=r3_hex4(s,i+2,limit); if(low<56320 || low>57343) return false;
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
#ifdef JSON_R3_TRACE
    out->trace[out->calls++]=(struct json_r3_leaf_call){i,limit,out->strings};
#endif
    size_t end=json_string_scan(s,i,limit,bytes+out->strings);
    out->strings+=end-i; i=end;
  }
  return false;
}

__attribute__((always_inline)) static inline bool r3_string(const uint8_t *s,size_t pos,size_t limit,
                                        uint64_t *tape,uint8_t *bytes,struct json_r3_counts *out) {
  size_t start=out->strings, i=pos+1;
#ifdef JSON_R3_TRACE
  out->trace[out->calls++]=(struct json_r3_leaf_call){i,limit,out->strings};
#endif
  size_t end=json_string_scan(s,i,limit,bytes+start);
  size_t length=end-i;
  out->strings=start+length;
  if(end==limit) return false;
  if(s[end]=='"') {
    tape[out->tape++]=5 | (uint64_t)start<<8 | (uint64_t)length<<36;
    return true;
  }
  return r3_string_rest(s,end,limit,start,tape,bytes,out);
}
