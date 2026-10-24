// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] this capture path is part of the conformance evidence.
#define _DARWIN_C_SOURCE
#include <errno.h>
#include <inttypes.h>
#include <libkern/OSCacheControl.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>

#if !defined(__APPLE__) || !defined(__aarch64__)
#error This harness requires macOS arm64.
#endif

enum { MIB = 1048576, CODE_SIZE = 288*MIB, ENTRY = 144*MIB, CAPTURE = ENTRY+4096, SCRATCH = 2048 };
typedef struct {
  uint64_t x[31], sp, pc, nzcv;
  uint64_t v[32][2];
} State;
typedef struct { State pre, post; uint64_t host_sp; } Context;
typedef struct { char name[32]; unsigned lo, bits, low, high, required[8], count; } Field;
typedef struct { char name[80], family[40]; uint32_t mask, bits; Field fields[12]; unsigned count; } Form;
typedef struct { uint32_t *code; size_t cursor; } Emitter;
typedef struct { uint64_t state; } Random;
_Static_assert(offsetof(State, v) == 272, "vector capture offsets");
_Static_assert(sizeof(State) == 784, "state capture offsets");

static void die(const char *message) { fprintf(stderr, "%s\n", message); exit(2); }
static uint64_t random64(Random *rng) {
  uint64_t z = (rng->state += UINT64_C(0x9e3779b97f4a7c15));
  z = (z ^ (z >> 30)) * UINT64_C(0xbf58476d1ce4e5b9);
  z = (z ^ (z >> 27)) * UINT64_C(0x94d049bb133111eb);
  return z ^ (z >> 31);
}
static unsigned range(Random *r, unsigned n) { return (unsigned)(random64(r) % n); }
static uint32_t field(uint32_t w, unsigned lo, unsigned n) { return (w >> lo) & ((1u << n)-1); }
static void set(uint32_t *w, unsigned lo, unsigned n, uint32_t value) {
  uint32_t mask = ((1u << n)-1) << lo;
  *w = (*w & ~mask) | ((value << lo) & mask);
}
static int is(const Form *f, const char *kind) { return strcmp(f->family, kind) == 0; }
static int known_family(const Form *f) {
  const char *families[] = {
    "mem-unsigned", "mem-register", "mem-pre", "mem-post", "mem-unscaled", "pair", "structure",
    "branch", "cond-branch", "compare-branch", "test-branch", "reg-branch", "literal",
    "vec-reg", "vec-unary", "vec-shift", "vec-to-gp", "movi", "ins", "dup-gp",
    "add-imm", "add-shift", "add-extend", "logic-shift", "logic-imm", "wide", "bitfield",
    "alu-reg", "multiply", "adr", "alu-unary", "ccmp", "select"
  };
  for (size_t i=0;i<sizeof(families)/sizeof(families[0]);i++)
    if (is(f,families[i])) return 1;
  return 0;
}
static void emit(Emitter *e, uint32_t w) {
  if (e->cursor >= CODE_SIZE/4) die("thunk exceeded code mapping");
  e->code[e->cursor++] = w;
}
static void at(Emitter *e, size_t byte) { e->cursor = byte/4; }
static void ldrx(Emitter *e, unsigned rt, unsigned rn, size_t off) {
  emit(e, 0xf9400000 | (uint32_t)(off/8)<<10 | rn<<5 | rt);
}
static void strx(Emitter *e, unsigned rt, unsigned rn, size_t off) {
  emit(e, 0xf9000000 | (uint32_t)(off/8)<<10 | rn<<5 | rt);
}
static void pair(Emitter *e, int load, int vector, unsigned rt, unsigned rt2, size_t off) {
  uint32_t op = vector ? (load ? 0xad400000 : 0xad000000) : (load ? 0xa9400000 : 0xa9000000);
  emit(e, op | (uint32_t)(off/(vector ? 16 : 8))<<15 | rt2<<10 | 31<<5 | rt);
}
static uint32_t branch_to(size_t from, size_t to) {
  return 0x14000000 | ((uint32_t)((int64_t)to-(int64_t)from)/4 & 0x03ffffff);
}
static void landing(Emitter *e, size_t addr, unsigned cap) {
  at(e, addr);
  strx(e, 0, cap, sizeof(State));
  emit(e, 0x10ffffe0); // [observed] ADR X0, #-4 captures this landing's entry address.
  strx(e, 0, cap, sizeof(State) + offsetof(State, pc));
  uint64_t capture = (uintptr_t)e->code+CAPTURE;
  for (unsigned k=0;k<4;k++) emit(e, (k ? 0xf2800000 : 0xd2800000) | k<<21 | ((capture>>(16*k))&65535)<<5);
  emit(e, 0xd61f0000); // [inferred] BR X0 reaches capture even from the extreme B displacement.
}
static void thunk(Emitter *e, uint32_t word, size_t pc, size_t target, int branches, unsigned cap) {
  at(e, ENTRY);
  emit(e, 0xd10383ff); // [observed] SUB SP, SP, #224: host callee-save frame.
  for (unsigned r = 19; r <= 29; r += 2) pair(e, 0, 0, r, r+1, (r-19)*8);
  for (unsigned r = 8; r <= 14; r += 2) pair(e, 0, 1, r, r+1, 96+(r-8)*16);
  emit(e, 0xaa0003e0 | cap); // [inferred] Rotate the context register outside all encoded operands.
  emit(e, 0x910003e1); // [observed] MOV X1, SP.
  strx(e, 1, cap, offsetof(Context, host_sp));
  strx(e, 18, cap, offsetof(State, x) + 18*8);
  strx(e, cap, cap, offsetof(State, x) + cap*8);
  ldrx(e, 0, cap, offsetof(State, sp));
  emit(e, 0x9100001f); // [observed] MOV SP, X0. Capture needs no access through this SP.
  ldrx(e, 0, cap, offsetof(State, nzcv));
  emit(e, 0xd51b4200); // [observed] MSR NZCV, X0.
  for (unsigned r = 0; r < 32; r++)
    emit(e, 0x3dc00000 | (uint32_t)((offsetof(State, v)+r*16)/16)<<10 | cap<<5 | r);
  for (unsigned r = 1; r < 31; r++)
    if (r != 18 && r != cap) ldrx(e, r, cap, r*8);
  ldrx(e, 0, cap, 0);
  emit(e, branch_to(e->cursor*4, pc));
  at(e, pc);
  emit(e, word);
  landing(e, pc+4, cap);
  if (branches) landing(e, target, cap);
  at(e, CAPTURE);
  for (unsigned r = 1; r < 31; r++) strx(e, r, cap, sizeof(State)+r*8);
  emit(e, 0x910003e0); // [observed] MOV X0, SP.
  strx(e, 0, cap, sizeof(State)+offsetof(State, sp));
  emit(e, 0xd53b4200); // [observed] MRS X0, NZCV.
  strx(e, 0, cap, sizeof(State)+offsetof(State, nzcv));
  for (unsigned r = 0; r < 32; r++)
    emit(e, 0x3d800000 | (uint32_t)((sizeof(State)+offsetof(State, v)+r*16)/16)<<10 | cap<<5 | r);
  ldrx(e, 0, cap, offsetof(Context, host_sp));
  emit(e, 0x9100001f); // [observed] MOV SP, X0 restores the host stack before any stack access.
  for (unsigned r = 8; r <= 14; r += 2) pair(e, 1, 1, r, r+1, 96+(r-8)*16);
  for (unsigned r = 19; r <= 29; r += 2) pair(e, 1, 0, r, r+1, (r-19)*8);
  emit(e, 0x910383ff); // [observed] ADD SP, SP, #224.
  emit(e, 0xd65f03c0); // [observed] RET X30 restored from the host frame.
}

static uint64_t sample_value(Random *r) {
  // [inferred] Mix boundaries with full-width random data to expose flag and zero-extension bugs.
  switch (range(r, 8)) {
    case 0: return 0;
    case 1: return UINT64_MAX;
    case 2: return UINT64_C(1) << range(r, 64);
    case 3: return UINT64_C(0x7fffffff);
    default: return random64(r);
  }
}
// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] range classes come from the checker, while safety is enforced independently here.
static void put_field(uint32_t *w, const Field *f, unsigned v) {
  if (f->lo == 32) { set(w,5,19,v>>2); set(w,29,2,v); }
  else if (f->lo == 33) { set(w,16,3,v>>5); set(w,5,5,v); }
  else set(w,f->lo,f->bits,v);
}
static uint32_t sample_word(const Form *f, Random *r, uint64_t c) {
  uint32_t w=f->bits; unsigned schedule=0;
  for (unsigned k=0;k<f->count;k++) {
    const Field *d=&f->fields[k];
    unsigned v=d->low+range(r,d->high-d->low+1);
    if (c>=schedule && c<schedule+d->count) v=d->required[c-schedule];
    schedule+=d->count;
    put_field(&w,d,v);
  }
  return w;
}
static int64_t sext(unsigned v, unsigned bits) {
  return ((int64_t)v ^ (INT64_C(1)<<(bits-1))) - (INT64_C(1)<<(bits-1));
}
static uint64_t inverse_odd(uint64_t x) {
  uint64_t v=x;
  for (unsigned k=0;k<6;k++) v*=2-x*v;
  return v;
}
static int logical_valid(uint32_t w) {
  unsigned n=field(w,22,1), ss=field(w,10,6), len=0, pattern=n*64+(~ss&63);
  while (pattern>>1) { len++; pattern>>=1; }
  return len>=1 && (ss&((1u<<len)-1))!=((1u<<len)-1);
}
static uint32_t sample(const Form *f, Random *r, uint64_t c, Context *ctx, uint8_t *scratch,
                       size_t pc, size_t *target, size_t *literal, int *branches, unsigned *cap) {
  for (unsigned tries=0;tries<100000;tries++) {
    uint32_t w=sample_word(f,r,c);
    unsigned rd=field(w,0,5), rn=field(w,5,5), rm=field(w,16,5);
    unsigned vector=(w>>26)&1, load=(w>>22)&1;
    int memory=!strncmp(f->family,"mem-",4) || is(f,"pair") || is(f,"structure");
    int wb=is(f,"mem-pre") || is(f,"mem-post") ||
      (is(f,"pair") && field(w,23,2)!=2) || (is(f,"structure") && f->bits==0x4cdf7000);
    // [inferred] These extra scheduled cases exercise aliases and alignment independently of field extrema.
    if (is(f,"mem-register") && c>=100 && c<=104) {
      rn=1; rm=c==100 ? 31 : (c==101 ? 1 : 2);
      set(&w,5,5,rn); set(&w,16,5,rm);
      set(&w,13,3,c==104 ? 6 : (c==103 ? 7 : 3));
    }
    if (wb && !is(f,"structure") && c==110) {
      rn=31; set(&w,5,5,31);
      set(&w,is(f,"pair") ? 15 : 12,is(f,"pair") ? 7 : 9,1);
    }
    if (memory) {
      if (rn==18 || (!vector && load && rd==18)) continue;
      unsigned rt2=field(w,10,5);
      if (is(f,"pair") && ((load && (rd==rt2 || rt2==18)) ||
          (wb && rn!=31 && (rn==rd || rn==rt2)))) continue;
      if (!vector && wb && rn!=31 && rn==rd) continue;
      if (is(f,"mem-register") && (rm==18 || (field(w,13,3)!=2 && field(w,13,3)!=3 &&
          field(w,13,3)!=6 && field(w,13,3)!=7))) continue;
    } else {
      int gp_dest=is(f,"vec-to-gp") || (is(f,"literal") && !vector) ||
        (!is(f,"ccmp") && !is(f,"branch") && !is(f,"cond-branch") &&
         !is(f,"compare-branch") && !is(f,"test-branch") && !is(f,"reg-branch") &&
         strncmp(f->family,"vec-",4) && !is(f,"movi") && !is(f,"ins") && !is(f,"dup-gp") && !is(f,"literal"));
      if (gp_dest && rd==18) continue;
      if (is(f,"reg-branch") && rn==18) continue;
      if (is(f,"logic-imm") && !logical_valid(w)) continue;
    }
    for (unsigned i=0;i<31;i++) ctx->pre.x[i]=sample_value(r);
    for (unsigned i=0;i<32;i++) { ctx->pre.v[i][0]=sample_value(r); ctx->pre.v[i][1]=sample_value(r); }
    ctx->pre.sp=(uintptr_t)scratch+1024;
    ctx->pre.nzcv=(uint64_t)range(r,16)<<28;
    *target=0; *literal=0; *branches=0;
    if (memory) {
      unsigned scale=vector ? 4 : w>>30;
      if (is(f,"pair")) scale=(w>>31) ? 3 : 2;
      unsigned bytes=(is(f,"pair") ? 2u : 1u)<<scale;
      int post=is(f,"mem-post") || (is(f,"pair") && field(w,23,2)==1) ||
        (is(f,"structure") && f->bits==0x4cdf7000);
      uint64_t off=0;
      if (is(f,"mem-unsigned")) off=(uint64_t)field(w,10,12)<<scale;
      else if (is(f,"pair")) off=(uint64_t)(sext(field(w,15,7),7)*(1<<scale));
      else if (is(f,"structure")) off=post ? 16 : 0;
      else if (!is(f,"mem-register")) off=(uint64_t)sext(field(w,12,9),9);
      unsigned pos=range(r,SCRATCH-bytes+1);
      uint64_t access=(uintptr_t)scratch+pos, base;
      if (is(f,"mem-register")) {
        unsigned opt=field(w,13,3), shift=field(w,12,1) ? scale : 0;
        uint64_t index=rm==31 ? 0 : sample_value(r), factor=UINT64_C(1)<<shift;
        if (c==102) index=UINT64_C(0x4000000000012345);
        if (c==103 || c==104) index=UINT64_C(0xffffffff80001235);
        if (rm==rn && rn!=31) {
          if (factor==1) { access&=~UINT64_C(1); index=access/2; }
          else index=access*inverse_odd(1+factor);
          if (opt==2 || opt==6) index=(uint32_t)index;
        }
        uint64_t extended= opt==2 ? (uint32_t)index : opt==6 ? (uint64_t)(int64_t)(int32_t)index : index;
        off=extended*factor;
        base=access-off;
        if (rm==rn && rn!=31) {
          if (opt==3 || opt==7) index=base;
          else index=(index&UINT64_C(0xffffffff)) | (base&UINT64_C(0xffffffff00000000));
          if (base!=index) continue;
        }
        if (rm!=31) ctx->pre.x[rm]=index;
      } else base=access-(post ? 0 : off);
      if (rn==31) {
        unsigned adjust=(unsigned)(-base)&15;
        access+=adjust; base+=adjust;
        if (access+bytes>(uintptr_t)scratch+SCRATCH) continue;
        ctx->pre.sp=base;
      } else ctx->pre.x[rn]=base;
      if (base+(post ? 0 : off)!=access) die("internal sampler: inconsistent effective address");
      if (access<(uintptr_t)scratch || access+bytes>(uintptr_t)scratch+SCRATCH) die("internal sampler: outside scratch");
    } else if (is(f,"branch") || is(f,"cond-branch") || is(f,"compare-branch") || is(f,"test-branch") || is(f,"literal")) {
      unsigned bits=is(f,"branch") ? 26 : is(f,"test-branch") ? 14 : 19;
      unsigned lo=is(f,"branch") ? 0 : 5;
      int64_t off=4*sext(field(w,lo,bits),bits);
      if (off>-40 && off<40) continue;
      size_t dest=(size_t)((int64_t)pc+off);
      if (llabs((int64_t)dest-ENTRY)<8192) continue;
      if (is(f,"literal")) *literal=dest;
      else {
        *branches=1; *target=dest;
        if (is(f,"compare-branch") && rd!=31) ctx->pre.x[rd]=c%2 ? 0 : 1;
        if (is(f,"test-branch") && rd!=31) {
          unsigned bit=field(w,19,5)+field(w,31,1)*32;
          ctx->pre.x[rd]=(ctx->pre.x[rd]&~(UINT64_C(1)<<bit)) | ((c%2 ? 0 : UINT64_C(1))<<bit);
        }
      }
    } else if (is(f,"reg-branch")) {
      *branches=1; *target=8192+4*range(r,CODE_SIZE/4-4096);
      if (llabs((int64_t)*target-(int64_t)pc)<64 || llabs((int64_t)*target-ENTRY)<8192) continue;
      ctx->pre.x[rn]=ctx->pre.pc+*target-pc;
    }
    // [inferred] Conservatively avoid every encoded register-sized field, even vector fields.
    unsigned start=range(r,11);
    for (unsigned k=0;k<11;k++) {
      unsigned candidate=19+(start+k)%11;
      if (candidate!=rd && candidate!=rn && candidate!=rm && candidate!=field(w,10,5)) {
        *cap=candidate; break;
      }
    }
    if ((w&f->mask)!=f->bits) die("sampler changed fixed form bits");
    return w;
  }
  die("could not sample the scheduled range class safely"); return 0;
}

static void parse_form(Form *f, char *line) {
  memset(f,0,sizeof(*f));
  char specs[2048];
  if (sscanf(line,"%79s %39s %" SCNx32 " %" SCNx32 " %2047s",f->name,f->family,&f->mask,&f->bits,specs)!=5)
    die("malformed template row");
  char *save=NULL;
  for (char *token=strtok_r(specs,";",&save); token; token=strtok_r(NULL,";",&save)) {
    if (f->count==12) die("too many declared fields");
    Field *d=&f->fields[f->count++]; char required[256];
    if (sscanf(token,"%31[^:]:%u:%u:%u:%u:%255s",d->name,&d->lo,&d->bits,&d->low,&d->high,required)!=6)
      die("malformed field declaration");
    char *rest=NULL;
    for (char *v=strtok_r(required,",",&rest);v;v=strtok_r(NULL,",",&rest)) {
      if (d->count==8) die("too many required field values");
      d->required[d->count++]=(unsigned)strtoul(v,NULL,10);
    }
  }
}

static void bytes_json(const uint8_t *p, size_t n) {
  fputs("\"0x",stdout); for (size_t i = 0; i < n; i++) printf("%02x",p[i]); putchar('"');
}
static void state_json(const State *s) {
  fputs("{\"x\":[",stdout);
  for (unsigned i=0;i<31;i++) printf("%s\"0x%016" PRIx64 "\"",i ? "," : "",s->x[i]);
  printf("],\"sp\":\"0x%016" PRIx64 "\",\"pc\":\"0x%016" PRIx64 "\",\"nzcv\":\"0x%x\",\"v\":[",
         s->sp,s->pc,(unsigned)(s->nzcv>>28)&15);
  for (unsigned i=0;i<32;i++) printf("%s\"0x%016" PRIx64 "%016" PRIx64 "\"",i ? "," : "",s->v[i][1],s->v[i][0]);
  fputs("],\"mem\":[]}",stdout);
}
static uint64_t number(const char *s) {
  char *end; errno=0; uint64_t n=strtoull(s,&end,0);
  if (errno || !*s || *s=='-' || *end) die("invalid numeric option");
  return n;
}
// @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] isolate alignment-fault probes so a host exception cannot masquerade as conformance.
static int probe_sp(void) {
  uint32_t *code=mmap(NULL,16384,PROT_READ|PROT_WRITE|PROT_EXEC,MAP_PRIVATE|MAP_ANON|MAP_JIT,-1,0);
  uint8_t *data=mmap(NULL,16384,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
  if (code==MAP_FAILED || data==MAP_FAILED) die("probe mmap failed");
  const uint32_t tests[]={0xf94003e2,0xf84017e2,0xf8401fe2};
  const char *names[]={"misaligned-SP-base","post-index-SP+1","pre-index-SP+1"};
  int failed=0;
  for (unsigned k=0;k<3;k++) {
    pthread_jit_write_protect_np(0);
    code[0]=0x910003e9; code[1]=0x9100001f; code[2]=tests[k];
    code[3]=0x9100013f; code[4]=0xd65f03c0;
    pthread_jit_write_protect_np(1); sys_icache_invalidate(code,20);
    pid_t child=fork(); if (child<0) die("probe fork failed");
    if (!child) { ((void (*)(void *))(void *)code)(data+1024+(k==0)); _exit(0); }
    int status; if (waitpid(child,&status,0)<0) die("probe wait failed");
    fprintf(stderr,"SP probe %s: %s=%d\n",names[k],WIFSIGNALED(status) ? "signal" : "exit",
      WIFSIGNALED(status) ? WTERMSIG(status) : WEXITSTATUS(status));
    if (k && (!WIFEXITED(status) || WEXITSTATUS(status))) failed=1;
  }
  munmap(code,16384); munmap(data,16384); return failed;
}
int main(int argc, char **argv) {
  if (argc==2 && !strcmp(argv[1],"--probe-sp")) return probe_sp();
  const char *templates=NULL; uint64_t seed=1, count=16; int generate_only=0;
  for (int i=1;i<argc;i++) {
    if (!strcmp(argv[i],"--generate-only")) { generate_only=1; continue; }
    if (i+1==argc) die("expected --templates FILE --seed N --cases-per-form K [--generate-only]");
    if (!strcmp(argv[i],"--templates")) templates=argv[++i];
    else if (!strcmp(argv[i],"--seed")) seed=number(argv[++i]);
    else if (!strcmp(argv[i],"--cases-per-form")) count=number(argv[++i]);
    else die("unknown option");
  }
  if (!templates || !count || count>1000000) die("templates and 1..1000000 cases per form required");
  FILE *input=fopen(templates,"r"); if (!input) { perror("templates"); return 2; }
  if (!pthread_jit_write_protect_supported_np()) die("pthread JIT write protection is unsupported");
  uint32_t *code=mmap(NULL,CODE_SIZE,PROT_READ|PROT_WRITE|PROT_EXEC,MAP_PRIVATE|MAP_ANON|MAP_JIT,-1,0);
  if (code==MAP_FAILED) { fprintf(stderr,"mmap(MAP_JIT): errno=%d (%s)\n",errno,strerror(errno)); return 2; }
  uint8_t *scratch=mmap(NULL,SCRATCH,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
  if (scratch==MAP_FAILED) { perror("mmap(scratch)"); return 2; }
  Context ctx __attribute__((aligned(16))); Random rng={seed};
  uint8_t before[SCRATCH], lit[16]; size_t total=0, form_count=0, old_pc=0, old_target=0, old_literal=0; char line[4096];
  setvbuf(stdout,NULL,_IOLBF,0);
  while (fgets(line,sizeof(line),input)) {
    Form f;
    parse_form(&f,line);
    if (!known_family(&f)) die("unknown sampler family; no hardware case executed");
    form_count++;
    for (uint64_t c=0;c<count;c++) {
      size_t pc=128*MIB+8192+4*range(&rng,(32*MIB-16384)/4);
      if (llabs((int64_t)pc-ENTRY)<8192) pc+=16384;
      memset(&ctx,0,sizeof(ctx)); ctx.pre.pc=(uintptr_t)code+pc;
      for (unsigned i=0;i<SCRATCH;i++) scratch[i]=(uint8_t)random64(&rng);
      memcpy(before,scratch,SCRATCH);
      size_t target,literal; int branches; unsigned cap=0;
      uint32_t word=sample(&f,&rng,c,&ctx,scratch,pc,&target,&literal,&branches,&cap);
      pthread_jit_write_protect_np(0);
      if (old_pc) memset((uint8_t *)code+old_pc,0,64);
      if (old_target) memset((uint8_t *)code+old_target,0,64);
      if (old_literal) memset((uint8_t *)code+old_literal,0,16);
      Emitter e={code,0}; thunk(&e,word,pc,target,branches,cap);
      old_pc=pc; old_target=target; old_literal=literal;
      if (literal) {
        for (unsigned i=0;i<16;i++) lit[i]=(uint8_t)random64(&rng);
        memcpy((uint8_t *)code+literal,lit,16);
      }
      pthread_jit_write_protect_np(1);
      sys_icache_invalidate((uint8_t *)code+ENTRY,8192);
      sys_icache_invalidate((uint8_t *)code+pc,64);
      if (target) sys_icache_invalidate((uint8_t *)code+target,64);
      // [inferred] Flush this breadcrumb before execution so a signal identifies its exact case.
      fprintf(stderr,"case %s #%" PRIu64 " word=0x%08x seed=%" PRIu64 "\n",f.name,c,word,seed);
      if (!generate_only) ((void (*)(Context *))((uint8_t *)code+ENTRY))(&ctx);
      else ctx.post=ctx.pre;
      printf("{\"source\":\"%s\",\"seed\":\"0x%016" PRIx64 "\",\"case\":%" PRIu64
        ",\"form\":\"%s\",\"word\":\"0x%08x\",\"code_address\":\"0x%016" PRIxPTR
        "\",\"scratch_base\":\"0x%016" PRIxPTR "\",\"literal_base\":\"0x%016" PRIxPTR "\",\"literal_memory\":",
        generate_only ? "generated-unexecuted" : "hardware",seed,c,f.name,word,(uintptr_t)code+pc,
        (uintptr_t)scratch,literal ? (uintptr_t)code+literal : 0);
      bytes_json(lit,literal ? 16 : 0);
      fputs(",\"pre\":",stdout); state_json(&ctx.pre);
      fputs(",\"pre_memory\":",stdout); bytes_json(before,SCRATCH);
      fputs(",\"post\":",stdout); state_json(&ctx.post);
      fputs(",\"post_memory\":",stdout); bytes_json(scratch,SCRATCH);
      printf(",\"capture_register\":%u,\"path\":\"%s\"}\n",cap,branches ? (ctx.post.pc==ctx.pre.pc+4 ? "not-taken" : "taken") : "sequential");
      total++;
    }
  }
  if (ferror(input) || ferror(stdout)) die("record I/O failed");
  fclose(input); munmap(code,CODE_SIZE); munmap(scratch,SCRATCH);
  fprintf(stderr,"\n%zu forms, %zu %s cases emitted\n",form_count,total,generate_only ? "unexecuted" : "hardware");
  return form_count ? 0 : 2;
}
