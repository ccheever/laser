/* @ref LLP 0068.037.000#what-to-measure — interleaved CPU trials and full cleanup. */
#include <dlfcn.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef struct { _Alignas(16) uint8_t bytes[256]; } Box;
typedef uint32_t (*ProbeS)(const uint8_t *, size_t, uint32_t);
typedef uint32_t (*ProbeR)(const uint8_t *, uint32_t, uint32_t);
typedef uint32_t (*ParseS)(Box *, const uint8_t *, size_t);
typedef uint32_t (*ParseR)(Box *, const uint8_t *, uint32_t);
typedef void (*End)(Box *);
typedef struct { const char *name; void *handle; int rust; ProbeS probe_s; ProbeR probe_r; ParseS parse_s; ParseR parse_r; End end; } Arm;
typedef struct { uint32_t len, start, expected; uint8_t *bytes; } Case;
static void fail(const char *why) { fprintf(stderr, "%s\n", why); exit(1); }
static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }
static uint64_t hash(const uint8_t *p, uint32_t n) {
    uint64_t h = 1469598103934665603ull;
    for (uint32_t i = 0; i < n; i++) h = (h ^ p[i]) * 1099511628211ull;
    return h;
}
static uint8_t *file(const char *path, uint32_t *size) {
    FILE *f = fopen(path, "rb"); if (!f) fail("missing input");
    if (fseek(f, 0, SEEK_END)) fail("input seek"); long n = ftell(f);
    if (n < 0 || n > 16777216) fail("input size"); rewind(f);
    uint8_t *b = malloc((size_t)n + 1); if (!b) fail("input allocation");
    if (fread(b, 1, (size_t)n, f) != (size_t)n) fail("input read");
    fclose(f); *size = (uint32_t)n; return b;
}
static uint64_t next(uint64_t *r) { *r ^= *r << 13; *r ^= *r >> 7; *r ^= *r << 17; return *r; }
int main(int argc, char **argv) {
    /* scan CASES 0 ROUNDS ITERATIONS LABEL ABI LIB ...; reader TEXT BAD ROUNDS ITERATIONS LABEL ABI LIB ... */
    if (argc < 12 || (argc - 6) % 3) return 2;
    int scan = !strcmp(argv[1], "scan"), bad = atoi(argv[3]);
    int rounds = atoi(argv[4]); uint32_t iterations = (uint32_t)strtoul(argv[5], NULL, 10);
    int arms = (argc - 6) / 3;
    if (rounds < 1 || rounds > 1000 || !iterations || iterations > 1000000 || arms > 16) return 2;
    uint32_t size; uint8_t *bytes = file(argv[2], &size); uint64_t original = hash(bytes,size);
    Case *cases = NULL; uint32_t count = 0;
    if (scan) {
        if (size < 4) fail("case header"); memcpy(&count, bytes, 4);
        if (!count || count > 100000) fail("case count");
        cases = calloc(count,sizeof(Case)); if (!cases) fail("case allocation");
        uint32_t at = 4;
        for (uint32_t i = 0; i < count; i++) {
            if (size - at < 12) fail("case entry");
            memcpy(&cases[i].len,bytes+at,4);memcpy(&cases[i].start,bytes+at+4,4);memcpy(&cases[i].expected,bytes+at+8,4);at += 12;
            if (cases[i].len > size - at || cases[i].start > cases[i].len || cases[i].expected < cases[i].start || cases[i].expected > cases[i].len) fail("case range");
            cases[i].bytes = bytes+at;at += cases[i].len;
        }
        if (at != size) fail("case trailing bytes");
    }
    Arm lib[16] = {0};
    for (int a = 0; a < arms; a++) {
        lib[a].name = argv[6+a*3];lib[a].rust=!strcmp(argv[7+a*3],"rust");
        if(strcmp(argv[7+a*3],"laser")&& !lib[a].rust)fail("unknown ABI");
        lib[a].handle = dlopen(argv[8+a*3],RTLD_NOW | RTLD_LOCAL);
        if (!lib[a].handle) fail(dlerror());
        if (scan) {
            if(lib[a].rust)lib[a].probe_r=(ProbeR)dlsym(lib[a].handle,"probe");else lib[a].probe_s=(ProbeS)dlsym(lib[a].handle,"probe");
            if(lib[a].rust?!lib[a].probe_r:!lib[a].probe_s)fail("missing probe");
            for(uint32_t i=0;i<count;i++){
                uint32_t answer=lib[a].rust?lib[a].probe_r(cases[i].bytes,cases[i].len,cases[i].start):lib[a].probe_s(cases[i].bytes,(size_t)cases[i].len,cases[i].start);
                if(answer!=cases[i].expected)fail("probe answer differs");
            }
        } else {
            if(lib[a].rust)lib[a].parse_r=(ParseR)dlsym(lib[a].handle,"json_parse");else lib[a].parse_s=(ParseS)dlsym(lib[a].handle,"json_parse");
            lib[a].end = (End)dlsym(lib[a].handle,"json_end");
            if((lib[a].rust?!lib[a].parse_r:!lib[a].parse_s)||!lib[a].end)fail("missing reader edge");
        }
    }
    uint64_t rng = 370001;
    for (int block = -3; block < rounds; block++) {
        int order[16];for(int i=0;i<arms;i++)order[i]=i;
        for(int i=arms-1;i>0;i--){int j=(int)(next(&rng)%(uint64_t)(i+1)),v=order[i];order[i]=order[j];order[j]=v;}
        for (int position=0;position<arms;position++) {
            int a=order[position];uint64_t checksum=0,expected=0;Box doc={0};
            if(scan)for(uint32_t i=0;i<count;i++)expected+=cases[i].expected;
            uint64_t start=now();
            for(uint32_t n=0;n<iterations;n++) {
                if(scan) {
                    for(uint32_t i=0;i<count;i++)checksum+=lib[a].rust?lib[a].probe_r(cases[i].bytes,cases[i].len,cases[i].start):lib[a].probe_s(cases[i].bytes,(size_t)cases[i].len,cases[i].start);
                } else {
                    uint32_t code=lib[a].rust?lib[a].parse_r(&doc,bytes,size):lib[a].parse_s(&doc,bytes,(size_t)size);checksum += code != 0;
                    lib[a].end(&doc);
                }
            }
            uint64_t elapsed=now()-start;
            if(scan ? checksum != expected*iterations : checksum != (uint64_t)bad*iterations) fail("timed answer differs");
            if(hash(bytes,size)!=original)fail("input changed");
            for(uint32_t i=0;i<256;i++)if(doc.bytes[i])fail("cleanup leaves document state");
            if(block>=0)printf("{\"block\":%d,\"position\":%d,\"arm\":\"%s\",\"nanoseconds\":%" PRIu64 ",\"checksum\":%" PRIu64 ",\"iterations\":%u,\"calls\":%" PRIu64 "}\n",block,position,lib[a].name,elapsed,checksum,iterations,(uint64_t)iterations*(scan?count:1));
        }
    }
    for(int a=0;a<arms;a++)dlclose(lib[a].handle);free(cases);free(bytes);return 0;
}
