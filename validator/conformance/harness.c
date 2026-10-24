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
#include <unistd.h>

#if !defined(__APPLE__) || !defined(__aarch64__)
#error This harness requires macOS arm64.
#endif

enum { CODE_SIZE = 65536, TEST_PC = 32768, CAPTURE = 61440, SCRATCH = 2048 };
typedef struct {
  uint64_t x[31], sp, pc, nzcv;
  uint64_t v[32][2];
} State;
typedef struct { State pre, post; uint64_t host_sp; } Context;
typedef struct { char name[80], family[40]; uint32_t mask, bits; } Form;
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
static unsigned gp(Random *r) {
  unsigned reg;
  do { reg = range(r, 32); } while (reg == 18 || reg == 28);
  return reg;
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
static void landing(Emitter *e, size_t addr) {
  at(e, addr);
  strx(e, 0, 28, sizeof(State));
  emit(e, 0x10ffffe0); // [observed] ADR X0, #-4 captures this landing's entry address.
  strx(e, 0, 28, sizeof(State) + offsetof(State, pc));
  emit(e, branch_to(e->cursor*4, CAPTURE));
}
static void thunk(Emitter *e, uint32_t word, size_t target, int branches) {
  at(e, 0);
  emit(e, 0xd10383ff); // [observed] SUB SP, SP, #224: host callee-save frame.
  for (unsigned r = 19; r <= 29; r += 2) pair(e, 0, 0, r, r+1, (r-19)*8);
  for (unsigned r = 8; r <= 14; r += 2) pair(e, 0, 1, r, r+1, 96+(r-8)*16);
  emit(e, 0xaa0003fc); // [observed] MOV X28, X0: reserved context pointer.
  emit(e, 0x910003e1); // [observed] MOV X1, SP.
  strx(e, 1, 28, offsetof(Context, host_sp));
  strx(e, 18, 28, offsetof(State, x) + 18*8);
  strx(e, 28, 28, offsetof(State, x) + 28*8);
  ldrx(e, 0, 28, offsetof(State, sp));
  emit(e, 0x9100001f); // [observed] MOV SP, X0. Capture needs no access through this SP.
  ldrx(e, 0, 28, offsetof(State, nzcv));
  emit(e, 0xd51b4200); // [observed] MSR NZCV, X0.
  for (unsigned r = 0; r < 32; r++)
    emit(e, 0x3dc00000 | (uint32_t)((offsetof(State, v)+r*16)/16)<<10 | 28<<5 | r);
  for (unsigned r = 1; r < 31; r++)
    if (r != 18 && r != 28) ldrx(e, r, 28, r*8);
  ldrx(e, 0, 28, 0);
  emit(e, branch_to(e->cursor*4, TEST_PC));
  at(e, TEST_PC);
  emit(e, word);
  landing(e, TEST_PC+4);
  if (branches) landing(e, target);
  at(e, CAPTURE);
  for (unsigned r = 1; r < 31; r++) strx(e, r, 28, sizeof(State)+r*8);
  emit(e, 0x910003e0); // [observed] MOV X0, SP.
  strx(e, 0, 28, sizeof(State)+offsetof(State, sp));
  emit(e, 0xd53b4200); // [observed] MRS X0, NZCV.
  strx(e, 0, 28, sizeof(State)+offsetof(State, nzcv));
  for (unsigned r = 0; r < 32; r++)
    emit(e, 0x3d800000 | (uint32_t)((sizeof(State)+offsetof(State, v)+r*16)/16)<<10 | 28<<5 | r);
  ldrx(e, 0, 28, offsetof(Context, host_sp));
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
static size_t landing_target(Random *r) {
  // [inferred] Both signs of each immediate are safe; disjoint slots leave entry/capture untouched.
  return (range(r, 2) ? 40960 : 8192) + 32*range(r, 384);
}
static void branch_offset(uint32_t *word, unsigned lo, unsigned bits, size_t target) {
  set(word, lo, bits, (uint32_t)((int64_t)target-TEST_PC)/4);
}
static uint32_t sample(const Form *f, Random *r, Context *ctx, uint8_t *scratch,
                       size_t *target, size_t *literal, int *branches) {
  uint32_t w = f->bits | ((uint32_t)random64(r) & ~f->mask);
  unsigned width = (w >> 31) ? 64 : 32;
  for (unsigned i = 0; i < 31; i++) ctx->pre.x[i] = sample_value(r);
  for (unsigned i = 0; i < 32; i++) {
    ctx->pre.v[i][0] = sample_value(r); ctx->pre.v[i][1] = sample_value(r);
  }
  ctx->pre.sp = (uintptr_t)scratch + 1024;
  ctx->pre.nzcv = (uint64_t)range(r, 16) << 28;
  *branches = 0; *literal = 0; *target = 0;
  if (!strncmp(f->family, "mem-", 4) || is(f, "pair") || is(f, "structure")) {
    int vector = (w >> 26) & 1, load = (w >> 22) & 1;
    unsigned rt = vector || !load ? range(r, 32) : gp(r), rn = gp(r);
    unsigned scale = vector ? 4 : w >> 30;
    unsigned rt2 = load ? gp(r) : range(r,32);
    if (is(f, "pair")) scale = (w >> 31) ? 3 : 2;
    int writeback = is(f,"mem-pre") || is(f,"mem-post") ||
      (is(f,"pair") && field(w,23,2)!=2) ||
      (is(f,"structure") && (w & 0xfffffc00)==0x4cdf7000);
    while ((!vector && writeback && rn != 31 && rn == rt) ||
           (is(f,"pair") && ((load && rt == rt2) ||
             (writeback && rn != 31 && (rn == rt || rn == rt2))))) {
      rn = gp(r); rt2 = load ? gp(r) : range(r,32);
    }
    set(&w, 0, 5, rt); set(&w, 5, 5, rn);
    unsigned bytes = is(f,"pair") ? 2u<<scale : 1u<<scale;
    int64_t off = 0;
    if (is(f, "mem-unsigned")) {
      unsigned max = (SCRATCH-bytes) >> scale;
      if (max > 4095) max = 4095;
      off = (int64_t)range(r,max+1) << scale;
      set(&w, 10, 12, (unsigned)off >> scale);
    } else if (is(f, "mem-register")) {
      unsigned rm;
      do { rm = gp(r); } while (rm == 31 || rm == rn);
      unsigned ext = (unsigned[]){2,3,6}[range(r, 3)];
      unsigned shifted = range(r, 2);
      set(&w, 16, 5, rm); set(&w, 13, 3, ext); set(&w, 12, 1, shifted);
      unsigned factor = 1u << (shifted ? scale : 0);
      unsigned max = (SCRATCH-bytes)/factor;
      off = (int64_t)range(r,max+1);
      if (ext != 2 && range(r,2)) off = -off;
      ctx->pre.x[rm] = ext == 3 ? (uint64_t)off :
        (random64(r) & UINT64_C(0xffffffff00000000)) | (uint32_t)off;
      off *= factor;
    } else if (is(f, "pair")) {
      set(&w, 10, 5, rt2);
      off = ((int64_t)range(r, 128)-64) * ((int64_t)1 << scale);
      if (rn == 31 && writeback) off &= ~INT64_C(15);
      set(&w, 15, 7, (uint32_t)(off >> scale));
    } else if (is(f, "structure")) {
      off = ((w & 0xfffffc00) == 0x4cdf7000) ? 16 : 0;
    } else {
      off = (int64_t)range(r, 512)-256;
      if (rn == 31 && writeback) off &= ~INT64_C(15);
      set(&w, 12, 9, (uint32_t)off);
    }
    int post = is(f, "mem-post") || (is(f, "pair") && field(w,23,2)==1) ||
      (is(f, "structure") && (w & 0xfffffc00)==0x4cdf7000);
    int64_t access_off = post ? 0 : off;
    int64_t lo = access_off < 0 ? -access_off : 0;
    int64_t hi = SCRATCH-bytes-(access_off > 0 ? access_off : 0);
    if (rn == 31) {
      lo = (lo+15) & ~INT64_C(15); hi &= ~INT64_C(15);
      // [inferred] An extreme displacement may leave no aligned SP base; resample this safe case.
      if (lo > hi) return sample(f,r,ctx,scratch,target,literal,branches);
    }
    unsigned pos = (unsigned)lo + (rn == 31 ? 16*range(r,(unsigned)(hi-lo)/16+1) :
      range(r,(unsigned)(hi-lo)+1));
    uint64_t address = (uintptr_t)scratch+pos;
    if (rn == 31) ctx->pre.sp = address; else ctx->pre.x[rn] = address;
    uint64_t access = address+access_off;
    if (access < (uintptr_t)scratch || access+bytes > (uintptr_t)scratch+SCRATCH)
      die("internal sampler: memory outside scratch");
  } else if (is(f, "branch") || is(f, "cond-branch") || is(f, "compare-branch") ||
             is(f, "test-branch") || is(f, "reg-branch")) {
    *branches = 1; *target = landing_target(r);
    if (is(f,"branch")) branch_offset(&w,0,26,*target);
    if (is(f,"cond-branch")) branch_offset(&w,5,19,*target);
    if (is(f,"compare-branch") || is(f,"test-branch")) {
      unsigned rt = gp(r); set(&w,0,5,rt);
      if (rt != 31) {
        if (is(f,"compare-branch")) ctx->pre.x[rt] = range(r,2) ? 0 : sample_value(r);
        else {
          unsigned bit = field(w,19,5) + ((w >> 31)*32);
          uint64_t mask = UINT64_C(1)<<bit;
          ctx->pre.x[rt] = (ctx->pre.x[rt] & ~mask) | (range(r,2) ? mask : 0);
        }
      }
      branch_offset(&w,5,is(f,"test-branch") ? 14 : 19,*target);
    }
    if (is(f,"reg-branch")) {
      unsigned rn; do { rn = gp(r); } while (rn == 31);
      set(&w,5,5,rn); ctx->pre.x[rn] = ctx->pre.pc+*target-TEST_PC;
    }
  } else if (is(f, "literal")) {
    set(&w,0,5,(w >> 26 & 1) ? range(r,32) : gp(r));
    *literal = landing_target(r);
    branch_offset(&w,5,19,*literal);
  } else if (!strncmp(f->family,"vec-",4) || is(f,"movi") || is(f,"ins") || is(f,"dup-gp")) {
    if (is(f,"vec-to-gp")) set(&w,0,5,gp(r));
    // [observed] All V registers are captured; vector destinations need no reservation.
  } else {
    if (!is(f,"ccmp")) set(&w,0,5,gp(r));
    if (is(f,"add-shift")) {
      set(&w,22,2,range(r,3)); set(&w,10,6,range(r,width));
    }
    if (is(f,"logic-shift")) set(&w,10,6,range(r,width));
    if (is(f,"add-extend")) set(&w,10,3,range(r,5));
    if (is(f,"wide")) set(&w,21,2,range(r,width/16));
    if (is(f,"bitfield")) { set(&w,16,6,range(r,width)); set(&w,10,6,range(r,width)); }
    if (is(f,"logic-imm")) {
      unsigned log = 1+range(r,width == 64 ? 6 : 5), size = 1u<<log;
      set(&w,22,1,size == 64); set(&w,16,6,range(r,64));
      set(&w,10,6,((~(size-1u)<<1) & 63) | range(r,size-1));
    }
  }
  if ((w & f->mask) != f->bits) die("sampler changed fixed form bits");
  return w;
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
int main(int argc, char **argv) {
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
  uint8_t before[SCRATCH], lit[16]; size_t total=0, form_count=0; char line[1024];
  setvbuf(stdout,NULL,_IOLBF,0);
  while (fgets(line,sizeof(line),input)) {
    Form f;
    if (sscanf(line,"%79s %39s %" SCNx32 " %" SCNx32,f.name,f.family,&f.mask,&f.bits)!=4)
      die("malformed template row");
    if (!known_family(&f)) die("unknown sampler family; no hardware case executed");
    form_count++;
    for (uint64_t c=0;c<count;c++) {
      memset(&ctx,0,sizeof(ctx)); ctx.pre.pc=(uintptr_t)code+TEST_PC;
      for (unsigned i=0;i<SCRATCH;i++) scratch[i]=(uint8_t)random64(&rng);
      memcpy(before,scratch,SCRATCH);
      size_t target,literal; int branches;
      uint32_t word=sample(&f,&rng,&ctx,scratch,&target,&literal,&branches);
      pthread_jit_write_protect_np(0);
      memset(code,0,CODE_SIZE);
      Emitter e={code,0}; thunk(&e,word,target,branches);
      if (literal) {
        for (unsigned i=0;i<16;i++) lit[i]=(uint8_t)random64(&rng);
        memcpy((uint8_t *)code+literal,lit,16);
      }
      pthread_jit_write_protect_np(1);
      sys_icache_invalidate(code,CODE_SIZE);
      // [inferred] Flush this breadcrumb before execution so a signal identifies its exact case.
      fprintf(stderr,"case %s #%" PRIu64 " word=0x%08x seed=%" PRIu64 "\n",f.name,c,word,seed);
      if (!generate_only) ((void (*)(Context *))(void *)code)(&ctx);
      else ctx.post=ctx.pre;
      printf("{\"source\":\"%s\",\"seed\":\"0x%016" PRIx64 "\",\"case\":%" PRIu64
        ",\"form\":\"%s\",\"word\":\"0x%08x\",\"code_address\":\"0x%016" PRIxPTR
        "\",\"scratch_base\":\"0x%016" PRIxPTR "\",\"literal_base\":\"0x%016" PRIxPTR "\",\"literal_memory\":",
        generate_only ? "generated-unexecuted" : "hardware",seed,c,f.name,word,(uintptr_t)code+TEST_PC,
        (uintptr_t)scratch,literal ? (uintptr_t)code+literal : 0);
      bytes_json(lit,literal ? 16 : 0);
      fputs(",\"pre\":",stdout); state_json(&ctx.pre);
      fputs(",\"pre_memory\":",stdout); bytes_json(before,SCRATCH);
      fputs(",\"post\":",stdout); state_json(&ctx.post);
      fputs(",\"post_memory\":",stdout); bytes_json(scratch,SCRATCH);
      printf(",\"path\":\"%s\"}\n",branches ? (ctx.post.pc==ctx.pre.pc+4 ? "not-taken" : "taken") : "sequential");
      total++;
    }
  }
  if (ferror(input) || ferror(stdout)) die("record I/O failed");
  fclose(input); munmap(code,CODE_SIZE); munmap(scratch,SCRATCH);
  fprintf(stderr,"\n%zu forms, %zu %s cases emitted\n",form_count,total,generate_only ? "unexecuted" : "hardware");
  return form_count ? 0 : 2;
}
