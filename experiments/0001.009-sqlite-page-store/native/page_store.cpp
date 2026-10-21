#include "page_store.h"
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <sys/stat.h>
#include <sys/resource.h>

struct Rows { uint64_t keys[900],values[900]; unsigned count; };
static ps_error row(void *context,uint64_t key,uint64_t value) {
  auto *rows=static_cast<Rows *>(context); if(rows->count==900) return PS_CAPACITY;
  rows->keys[rows->count]=key; rows->values[rows->count++]=value; return PS_OK;
}
static bool same(const char *a,const char *b) { return std::strcmp(a,b)==0; }
static ps_error insert_fixture(ps_store *store,bool initial,bool rollback=false) {
  ps_error r=ps_begin(store); if(r!=PS_OK) return r;
  unsigned start=initial?0:96,end=initial?96:160;
  for(unsigned i=start;i<end;++i) { r=ps_insert(store,i,i*10+(initial?1:7)); if(r!=PS_OK) return r; }
  if(!initial) for(unsigned i=0;i<16;++i) { r=ps_insert(store,i,i*10+9); if(r!=PS_OK) return r; }
  return rollback?ps_rollback(store):ps_commit(store);
}
static ps_error logical_selftest(ps_store *store,unsigned &passed,unsigned &failed) {
  auto check=[&](bool condition) { if(condition) ++passed; else ++failed; };
  ps_error r=ps_begin(store); if(r!=PS_OK) return r;
  ps_cursor cursor{}; r=ps_cursor_open(store,&cursor); if(r!=PS_OK) return r;
  uint64_t key=0,value=0; r=ps_cursor_next(&cursor,&key,&value); check(r==PS_OK && key==0 && value==1);
  // The retained cursor must survive leaf splits by logical re-seek.
  for(unsigned i=96;i<145;++i) { r=ps_insert(store,i,i*10+7); if(r!=PS_OK) { ps_cursor_close(&cursor); return r; } }
  r=ps_cursor_next(&cursor,&key,&value); check(r==PS_OK && key==1 && value==11);
  ps_cursor_close(&cursor); r=ps_rollback(store); if(r!=PS_OK) return r;
  r=ps_cursor_next(&cursor,&key,&value); check(r==PS_STALE);
  r=ps_lookup(store,96,&value); check(r==PS_NOT_FOUND);
  // A live cursor is invalidated by a new transaction boundary.
  r=ps_cursor_open(store,&cursor); if(r!=PS_OK) return r;
  r=ps_begin(store); if(r!=PS_OK) { ps_cursor_close(&cursor); return r; }
  r=ps_cursor_next(&cursor,&key,&value); check(r==PS_STALE); ps_cursor_close(&cursor);
  r=ps_rollback(store); if(r!=PS_OK) return r;
  r=ps_begin(store); if(r!=PS_OK) return r;
  r=ps_insert(store,UINT64_MAX,UINT64_MAX); if(r!=PS_OK) return r;
  r=ps_lookup(store,UINT64_MAX,&value); check(r==PS_OK && value==UINT64_MAX);
  r=ps_rollback(store); if(r!=PS_OK) return r;
  r=ps_begin(store); if(r!=PS_OK) return r;
  unsigned inserted=0;
  for(unsigned i=96;i<1000;++i) {
    r=ps_insert(store,i,i*10+7);
    if(r==PS_CAPACITY) break;
    if(r!=PS_OK) return r;
    ++inserted;
  }
  check(r==PS_CAPACITY && inserted>0 && ps_tx_state(store)==1);
  r=ps_rollback(store); if(r!=PS_OK) return r;
  r=ps_lookup(store,96,&value); check(r==PS_NOT_FOUND);
  return failed?PS_STATE:PS_OK;
}
static void print_metrics(const ps_env &e) {
#define METRIC(name) std::printf("\"" #name "\":%llu,",(unsigned long long)e.name)
  std::printf("\"metrics\":{");
  METRIC(allocations); METRIC(allocation_bytes); METRIC(live_allocations); METRIC(live_bytes); METRIC(peak_bytes);
  METRIC(owned_fds); METRIC(reads); METRIC(writes); METRIC(read_bytes); METRIC(write_bytes); METRIC(syncs); METRIC(truncates);
  METRIC(page_lookups); METRIC(cache_hits); METRIC(evictions); METRIC(reservations); METRIC(validations); METRIC(splits);
  METRIC(access_payload_copies); METRIC(algorithm_record_copy_bytes); METRIC(journal_copy_bytes);
  std::printf("\"recovery_copy_bytes\":%llu}",(unsigned long long)e.recovery_copy_bytes);
#undef METRIC
}
int main(int argc,char **argv) {
  const char *directory=nullptr,*command="inspect",*style_name="callback",*trace_path=nullptr;
  ps_env env; ps_env_init(&env); ps_style style=PS_CALLBACK; uint64_t seed=0;
  for(int i=1;i<argc;++i) {
    const char *arg=argv[i];
    if(same(arg,"--selftest")) command="selftest";
    else if(same(arg,"--bench")) command="bench";
    else if(same(arg,"--persistent")) env.persistent=1;
    else if(i+1<argc && same(arg,"--dir")) directory=argv[++i];
    else if(i+1<argc && same(arg,"--command")) command=argv[++i];
    else if(i+1<argc && same(arg,"--style")) style_name=argv[++i];
    else if(i+1<argc && same(arg,"--fault-kind")) env.fault_kind=argv[++i];
    else if(i+1<argc && same(arg,"--fault-at")) env.fault_at=std::strtoull(argv[++i],nullptr,10);
    else if(i+1<argc && same(arg,"--trace")) trace_path=argv[++i];
    else if(i+1<argc && same(arg,"--seed")) seed=std::strtoull(argv[++i],nullptr,10);
    else if(i+1<argc && same(arg,"--stop-after")) env.stop_after=std::strtoull(argv[++i],nullptr,10);
    else if(i+1<argc && same(arg,"--crash-at")) env.crash_at=std::strtoull(argv[++i],nullptr,10);
    else if(i+1<argc && same(arg,"--bug")) env.bug=argv[++i];
    else { std::fprintf(stderr,"unknown/missing argument: %s\n",arg); return 2; }
  }
  if(!directory) { std::fprintf(stderr,"--dir DIR required\n"); return 2; }
  if(same(style_name,"scoped")) style=PS_SCOPED; else if(same(style_name,"direct")) style=PS_DIRECT;
  else if(!same(style_name,"callback")) return 2;
  if(env.fault_kind && !same(env.fault_kind,"io") && !same(env.fault_kind,"alloc")) return 2;
  if(trace_path) { env.trace=std::fopen(trace_path,"w"); if(!env.trace) { std::perror("trace"); return 2; } }
  bool initial=same(command,"init"),selftest=same(command,"selftest"),bench=same(command,"bench");
  if(!initial && !selftest && !bench && !same(command,"inspect") && !same(command,"recover") && !same(command,"transact") && !same(command,"rollback")) return 2;
  if(initial) { if(::mkdir(directory,0700)!=0) { struct stat st; if(::stat(directory,&st)!=0 || !S_ISDIR(st.st_mode)) return 2; } }
  ps_store *store=nullptr; Rows rows{}; unsigned passed=0,failed=0; uint64_t digest=0;
  auto start=std::chrono::steady_clock::now();
  ps_error result=ps_open(&env,directory,initial,style,&store);
  if(result==PS_OK && initial) result=insert_fixture(store,true);
  if(result==PS_OK && (same(command,"transact") || same(command,"rollback") || bench)) result=insert_fixture(store,false,same(command,"rollback"));
  if(result==PS_OK && selftest) {
    result=ps_access_selftest(store,&passed,&failed);
    if(result==PS_OK) result=logical_selftest(store,passed,failed);
  }
  if(result==PS_OK && bench) {
    for(unsigned round=0;round<120;++round) for(unsigned i=0;i<160;++i) {
      uint64_t value=0; result=ps_lookup(store,(i*47)%160,&value); if(result!=PS_OK) break; digest^=value+round;
    }
  }
  if(result==PS_OK) result=ps_scan(store,row,&rows);
  int tx=ps_tx_state(store); ps_error cleanup=ps_close(&store);
  uint64_t refused_allocations=env.live_allocations,refused_bytes=env.live_bytes,refused_fds=env.owned_fds;
  bool retained_after_refusal=store!=nullptr;
  ps_error cleanup_retry=PS_OK;
  if(cleanup!=PS_OK) {
    const char *kind=env.fault_kind; env.fault_kind=nullptr;
    cleanup_retry=ps_close(&store); env.fault_kind=kind;
  }
  auto stop=std::chrono::steady_clock::now();
  uint64_t elapsed=std::chrono::duration_cast<std::chrono::nanoseconds>(stop-start).count();
  bool ok=result==PS_OK && cleanup==PS_OK;
  struct rusage usage{}; getrusage(RUSAGE_SELF,&usage);
#ifdef __APPLE__
  const char *rss_unit="bytes";
#else
  const char *rss_unit="KiB";
#endif
  std::printf("{\"ok\":%s,\"error\":\"%s\",\"cleanup_error\":\"%s\",\"operation\":\"%s\",\"style\":\"%s\",\"seed\":%llu,\"tx_state\":%d,\"elapsed_ns\":%llu,\"digest\":%llu,\"rows\":[",ok?"true":"false",ps_error_name(result),ps_error_name(cleanup),command,style_name,(unsigned long long)seed,tx,(unsigned long long)elapsed,(unsigned long long)digest);
  for(unsigned i=0;i<rows.count;++i) std::printf("%s[%llu,%llu]",i?",":"",(unsigned long long)rows.keys[i],(unsigned long long)rows.values[i]);
  std::printf("],\"max_rss\":%llu,\"max_rss_unit\":\"%s\",\"selftest\":{\"passed\":%u,\"failed\":%u},\"cleanup_retry_error\":\"%s\",\"initial_resources\":{\"live_allocations\":%llu,\"live_bytes\":%llu,\"owned_fds\":%llu,\"retained_owner\":%s},",(unsigned long long)usage.ru_maxrss,rss_unit,passed,failed,ps_error_name(cleanup_retry),(unsigned long long)refused_allocations,(unsigned long long)refused_bytes,(unsigned long long)refused_fds,retained_after_refusal?"true":"false"); print_metrics(env);
  std::printf(",\"fault\":{\"kind\":\"%s\",\"at\":%llu,\"persistent\":%s,\"count\":%llu,\"triggered\":%llu,\"site\":\"%s\"},\"resources\":{\"live_allocations\":%llu,\"live_bytes\":%llu,\"owned_fds\":%llu,\"retained_owner\":%s}}\n",env.fault_kind?env.fault_kind:"",(unsigned long long)env.fault_at,env.persistent?"true":"false",(unsigned long long)env.fault_count,(unsigned long long)env.fault_triggered,env.fault_site?env.fault_site:"",(unsigned long long)env.live_allocations,(unsigned long long)env.live_bytes,(unsigned long long)env.owned_fds,store?"true":"false");
  if(env.trace) std::fclose(env.trace);
  // A process exit releases retained resources; the JSON reports ownership before exit.
  return ok?0:1;
}
