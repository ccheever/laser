#include "page_store.h"
#include <stdio.h>
/* Run against a copy of the initial 96-row fixture, with either candidate core. */
int main(int argc,char **argv) {
  if(argc!=2) return 2;
  ps_env env; ps_env_init(&env); ps_store *store=NULL;
  ps_error open=ps_open(&env,argv[1],0,PS_CALLBACK,&store);
  if(open!=PS_OK || ps_begin(store)!=PS_OK || ps_insert(store,0,9)!=PS_OK ||
     ps_insert(store,30,309)!=PS_OK || ps_insert(store,60,609)!=PS_OK) return 2;
  env.fault_kind="io"; env.fault_count=0; env.fault_at=5;
  ps_error rollback=ps_rollback(store); int state=ps_tx_state(store);
  env.fault_kind=NULL;
  ps_error commit=ps_commit(store); uint64_t observed=0;
  ps_error lookup=ps_lookup(store,30,&observed);
  ps_error retry=commit==PS_STATE?ps_rollback(store):PS_STATE;
  ps_error close=ps_close(&store);
  ps_error reopen=ps_open(&env,argv[1],0,PS_CALLBACK,&store);
  uint64_t a=0,b=0,c=0;
  ps_error read0=ps_lookup(store,0,&a),read30=ps_lookup(store,30,&b),read60=ps_lookup(store,60,&c);
  ps_error final_close=ps_close(&store);
  int safe=rollback==PS_IO && state==2 && commit==PS_STATE && lookup==PS_STATE && retry==PS_OK &&
    close==PS_OK && reopen==PS_OK && read0==PS_OK && read30==PS_OK && read60==PS_OK &&
    a==1 && b==301 && c==601 && final_close==PS_OK && !env.live_allocations && !env.owned_fds;
  printf("{\"ok\":%s,\"open\":\"%s\",\"rollback\":\"%s\",\"state_after_failed_rollback\":%d,\"commit_after_failed_rollback\":\"%s\",\"lookup_after_failed_rollback\":\"%s\",\"rollback_retry\":\"%s\",\"close\":\"%s\",\"reopen\":\"%s\",\"rows\":[[0,%llu],[30,%llu],[60,%llu]],\"live_allocations\":%llu,\"owned_fds\":%llu}\n",
    safe?"true":"false",ps_error_name(open),ps_error_name(rollback),state,ps_error_name(commit),ps_error_name(lookup),ps_error_name(retry),ps_error_name(close),ps_error_name(reopen),
    (unsigned long long)a,(unsigned long long)b,(unsigned long long)c,(unsigned long long)env.live_allocations,(unsigned long long)env.owned_fds);
  return safe?0:1;
}
