/* One warm-up, one scoped parse/probe, then cleanup; never used for timing. */
#include <dlfcn.h>
#include <inttypes.h>
#include <libproc.h>
#include <malloc/malloc.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
typedef struct { _Alignas(16) uint8_t bytes[256]; } Box;
static void fail(const char *s){fprintf(stderr,"%s\n",s);exit(1);}
static uint64_t foot(void){struct rusage_info_v4 r;if(proc_pid_rusage(getpid(),RUSAGE_INFO_V4,(rusage_info_t *)&r))fail("footprint unavailable");return r.ri_lifetime_max_phys_footprint;}
int main(int argc,char **argv){
 if(argc!=6)return 2;int rust=!strcmp(argv[5],"rust");if(strcmp(argv[5],"laser")&&!rust)fail("unknown ABI");FILE*f=fopen(argv[2],"rb");if(!f)fail("input missing");fseek(f,0,SEEK_END);long size=ftell(f);if(size<0||size>16777216)fail("size");rewind(f);uint8_t*text=malloc((size_t)size+1);if(fread(text,1,(size_t)size,f)!=(size_t)size)fail("read");fclose(f);
 void*h=dlopen(argv[1],RTLD_NOW|RTLD_LOCAL);if(!h)fail(dlerror());
 uint32_t(*parse_s)(Box*,const uint8_t*,size_t)=(void*)dlsym(h,"json_parse");uint32_t(*parse_r)(Box*,const uint8_t*,uint32_t)=(void*)dlsym(h,"json_parse");void(*end)(Box*)=(void*)dlsym(h,"json_end");
 uint32_t(*probe_s)(const uint8_t*,size_t,uint32_t)=(void*)dlsym(h,"probe");uint32_t(*probe_r)(const uint8_t*,uint32_t,uint32_t)=(void*)dlsym(h,"probe");
 void(*reset)(void)=(void*)dlsym(h,"pay_reset");uint64_t(*counter)(uint32_t)=(void*)dlsym(h,"pay_counter");int scanner=!strcmp(argv[3],"scan"),instrumented=atoi(argv[4]);
 if(instrumented&&(!reset||!counter))fail("instrumentation absent");Box d={0};
 if(scanner){if(rust?!probe_r:!probe_s)fail("probe absent");if(rust)probe_r((const uint8_t*)"abc",3,0);else probe_s((const uint8_t*)"abc",(size_t)3,0);}else{if((rust?!parse_r:!parse_s)||!end)fail("reader absent");uint32_t code=rust?parse_r(&d,(const uint8_t*)"1",1):parse_s(&d,(const uint8_t*)"1",(size_t)1);if(code)fail("warmup");end(&d);}
 if(reset)reset();uint64_t initial_live=counter?counter(3):0;malloc_statistics_t before,after;malloc_zone_statistics(NULL,&before);uint64_t initial=foot();
 uint32_t answer=scanner?(rust?probe_r(text,(uint32_t)size,0):probe_s(text,(size_t)size,0)):(rust?parse_r(&d,text,(uint32_t)size):parse_s(&d,text,(size_t)size));malloc_zone_statistics(NULL,&after);uint64_t peak=foot(),live=counter?counter(3):0,heap_peak=counter?counter(4):0;
 if(!scanner)end(&d);uint64_t final_live=counter?counter(3):0;for(unsigned i=0;i<256;i++)if(d.bytes[i])fail("document remains after end");
 printf("{\"answer\":%u,\"footprint_before\":%" PRIu64 ",\"footprint_peak\":%" PRIu64 ",\"footprint_delta\":%" PRIu64 ",\"retained_blocks_delta\":%lld,\"retained_heap_delta\":%lld,\"alloc_requests\":%" PRIu64 ",\"realloc_requests\":%" PRIu64 ",\"free_requests\":%" PRIu64 ",\"live_before\":%" PRIu64 ",\"scoped_live_bytes\":%" PRIu64 ",\"scoped_peak_bytes\":%" PRIu64 ",\"live_after_end\":%" PRIu64 "}\n",answer,initial,peak,peak>=initial?peak-initial:0,(long long)after.blocks_in_use-(long long)before.blocks_in_use,(long long)after.size_in_use-(long long)before.size_in_use,counter?counter(0):0,counter?counter(1):0,counter?counter(2):0,initial_live,live,heap_peak,final_live);
 dlclose(h);free(text);return 0;
}
