#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <dlfcn.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_THREAD_CPUTIME_ID,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
int main(int c,char**v){void*l=dlopen(v[1],RTLD_NOW),*f=dlopen(v[2],RTLD_NOW);uint32_t n=1<<16;uint64_t*x=malloc(n*8);uint8_t*s=malloc(n);for(uint32_t i=0;i<n;i++)x[i]=i*2654435761ull,s[i]=' ';
 #define RACE(name,call_w,call_k,per) {double b[2]={1e9,1e9};volatile uint64_t q=0;for(int r=0;r<80;r++)for(int k=0;k<2;k++){double t=now();for(int j=0;j<8;j++)q+=k?call_k:call_w;t=now()-t;if(t<b[k])b[k]=t;}printf("%-8s plain %.4f, with the abstraction %.4f ns per element, %.2f times\n",name,b[0]*1e6/8/(per),b[1]*1e6/8/(per),b[1]/b[0]);}
 #define A(d,s) ((uint32_t(*)(const void*,size_t,uint64_t))dlsym(d,s))
 #define B(d,s) ((uint64_t(*)(const void*,size_t,uint64_t))dlsym(d,s))
 RACE("find",A(l,"find_w")(x,n,7),A(l,"find_k")(x,n,7),n) RACE("method",B(f,"method_w")(s,n,0),B(f,"method_k")(s,n,0),n)}
