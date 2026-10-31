// [inferred] Optional in-process SIGPROF PC histogram; no privileged task attach.
// Separate diagnostic runs only. The normal timing path never starts this timer.
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/time.h>
#include <sys/ucontext.h>
#include <dlfcn.h>
static struct { uintptr_t pc; unsigned count; } hits[65536];
static void tick(int sig,siginfo_t *info,void *context) {
  (void)sig; (void)info;
  uintptr_t pc=((ucontext_t *)context)->uc_mcontext->__ss.__pc;
  size_t h=(pc>>2)&65535;
  while(hits[h].pc && hits[h].pc!=pc) h=(h+1)&65535;
  hits[h].pc=pc; hits[h].count++;
}
void json_profile_start(void) {
  struct sigaction action={0}; action.sa_sigaction=tick; action.sa_flags=SA_SIGINFO;
  sigemptyset(&action.sa_mask); if(sigaction(SIGPROF,&action,0)) abort();
  struct itimerval timer={{0,1000},{0,1000}}; if(setitimer(ITIMER_PROF,&timer,0)) abort();
}
void json_profile_stop(const char *path) {
  struct itimerval timer={0}; setitimer(ITIMER_PROF,&timer,0);
  FILE *f=fopen(path,"w"); if(!f) abort();
  Dl_info info; dladdr((void *)json_profile_start,&info);
  fprintf(f,"# load_address %p; 1ms ITIMER_PROF; PCs are ASLR-relative offsets\n",info.dli_fbase);
  for(size_t i=0;i<65536;i++) if(hits[i].count)
    fprintf(f,"0x%lx %u\n",(unsigned long)(hits[i].pc-(uintptr_t)info.dli_fbase),hits[i].count);
  fclose(f);
}
