#include "page_store.h"
#include <stdio.h>
/* A separately compiled C11 host exercises only the declared C ABI. */
struct context { ps_store *store; unsigned rows; int reentry_ok; };
static ps_error receive(void *opaque,uint64_t key,uint64_t value) {
  struct context *context=(struct context *)opaque;
  uint64_t found=0;
  if(ps_lookup(context->store,key,&found)==PS_REENTRY) context->reentry_ok=1;
  if(value!=key*10+1) return PS_STATE;
  ++context->rows;
  return PS_OK;
}
static ps_error count_row(void *opaque,uint64_t key,uint64_t value) {
  (void)key; (void)value; ++*(unsigned *)opaque; return PS_OK;
}
/* Exercise every restore/clear boundary, including continuing after-effect failure. */
static int failed_rollback(ps_env *env,ps_store **owner,const char *directory) {
  for(unsigned persistent=0;persistent<2;++persistent) for(unsigned at=1;at<=5;++at) {
    ps_store *store=*owner;
    if(ps_begin(store)!=PS_OK || ps_insert(store,0,9)!=PS_OK ||
       ps_insert(store,30,309)!=PS_OK || ps_insert(store,60,609)!=PS_OK) return 0;
    env->fault_kind="io"; env->fault_count=0; env->fault_at=at; env->persistent=persistent;
    if(ps_rollback(store)!=PS_IO || ps_tx_state(store)!=2) return 0;
    uint64_t value=0; unsigned delivered=0; ps_cursor cursor={0};
    if(ps_commit(store)!=PS_STATE || ps_begin(store)!=PS_STATE ||
       ps_lookup(store,0,&value)!=PS_STATE || ps_insert(store,0,9)!=PS_STATE ||
       ps_cursor_open(store,&cursor)!=PS_STATE || ps_scan(store,count_row,&delivered)!=PS_STATE || delivered) return 0;
    if(persistent && (ps_close(owner)!=PS_IO || *owner!=store)) return 0;
    env->fault_kind=NULL; env->persistent=0;
    if(ps_rollback(store)!=PS_OK || ps_tx_state(store)!=0 ||
       ps_lookup(store,0,&value)!=PS_OK || value!=1 ||
       ps_lookup(store,30,&value)!=PS_OK || value!=301 ||
       ps_lookup(store,60,&value)!=PS_OK || value!=601) return 0;
    if(ps_close(owner)!=PS_OK || ps_open(env,directory,0,PS_CALLBACK,owner)!=PS_OK) return 0;
    if(ps_lookup(*owner,0,&value)!=PS_OK || value!=1 ||
       ps_lookup(*owner,30,&value)!=PS_OK || value!=301 ||
       ps_lookup(*owner,60,&value)!=PS_OK || value!=601) return 0;
  }
  return 1;
}
int main(int argc,char **argv) {
  if(argc!=2) { fprintf(stderr,"usage: c_host EXISTING_BASE_DIR\n"); return 2; }
  ps_env env; ps_env_init(&env); ps_store *store=NULL;
  ps_error error=ps_open(&env,argv[1],0,PS_CALLBACK,&store);
  struct context context={store,0,0};
  if(error==PS_OK) error=ps_scan(store,receive,&context);
  ps_cursor cursor={0};
  if(error==PS_OK) error=ps_cursor_open(store,&cursor);
  int ownership=0;
  if(error==PS_OK) {
    ps_store *same=store;
    ownership=ps_close(&store)==PS_BUSY && store==same;
    ps_cursor_close(&cursor);
  }
  int uncertain_commit=0,uncertain_rollback=0,uncertain_close=0,uncertain_reopen=0;
  if(error==PS_OK) error=ps_begin(store);
  if(error==PS_OK) error=ps_insert(store,0,1);
  if(error==PS_OK) {
    /* One dirty leaf plus metadata/truncate/db-sync/clear/clear-sync = six calls. */
    env.fault_kind="io"; env.fault_count=0; env.fault_at=6;
    uncertain_commit=ps_commit(store)==PS_IO && ps_tx_state(store)==3;
    uncertain_rollback=ps_rollback(store)==PS_STATE;
    uncertain_close=ps_close(&store)==PS_OK && store==NULL;
    env.fault_kind=NULL;
    uint64_t value=0;
    error=ps_open(&env,argv[1],0,PS_CALLBACK,&store);
    uncertain_reopen=error==PS_OK && ps_lookup(store,0,&value)==PS_OK && value==1;
  }
  int rollback_failure_safe=error==PS_OK && failed_rollback(&env,&store,argv[1]);
  ps_error close_error=ps_close(&store);
  int ok=error==PS_OK && close_error==PS_OK && context.rows==96 && context.reentry_ok && ownership && uncertain_commit && uncertain_rollback && uncertain_close && uncertain_reopen && rollback_failure_safe && !store && !env.live_allocations && !env.owned_fds;
  printf("{\"ok\":%s,\"rows\":%u,\"reentry_rejected\":%s,\"close_retains_owner\":%s,\"uncertain_commit\":%s,\"uncertain_rollback_refused\":%s,\"uncertain_close\":%s,\"uncertain_reopen\":%s,\"failed_rollback_blocks_operations\":%s,\"failed_rollback_retry_restores\":%s,\"rollback_failure_cases\":%u,\"live_allocations\":%llu,\"owned_fds\":%llu}\n",ok?"true":"false",context.rows,context.reentry_ok?"true":"false",ownership?"true":"false",uncertain_commit?"true":"false",uncertain_rollback?"true":"false",uncertain_close?"true":"false",uncertain_reopen?"true":"false",rollback_failure_safe?"true":"false",rollback_failure_safe?"true":"false",rollback_failure_safe?10u:0u,(unsigned long long)env.live_allocations,(unsigned long long)env.owned_fds);
  return ok?0:1;
}
