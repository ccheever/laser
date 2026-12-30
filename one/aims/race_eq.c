#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <dlfcn.h>
typedef uint32_t (*F)(const uint32_t *, size_t, uint32_t);
static double now(void){struct timespec t;clock_gettime(CLOCK_THREAD_CPUTIME_ID,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
int main(int c,char**v){void*d=dlopen(v[1],RTLD_NOW);F f[3]={(F)dlsym(d,"eq_w"),(F)dlsym(d,"eq_k"),(F)dlsym(d,"eqf_k")};uint32_t n=1<<16,*x=malloc(n*4);for(uint32_t i=0;i<n;i++)x[i]=i*2654435761u>>28;
 double best[3]={1e9,1e9,1e9};volatile uint32_t s=0;for(int r=0;r<40;r++)for(int k=0;k<3;k++){double t=now();for(int j=0;j<20;j++)s+=f[k](x,n,j&15);t=now()-t;if(t<best[k])best[k]=t;}
 printf("ns per element: word %.3f, record with == %.3f, record with the field written out %.3f\n",best[0]*1e6/20/n,best[1]*1e6/20/n,best[2]*1e6/20/n);}
