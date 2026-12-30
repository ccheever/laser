#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <dlfcn.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_THREAD_CPUTIME_ID,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
int main(int c,char**v){void*d=dlopen(v[1],RTLD_NOW);uint32_t n=1<<16,*x=malloc(n*8);uint8_t*s=malloc(n);for(uint32_t i=0;i<n;i++)x[i]=(i*2654435761u)>>14,s[i]=i%7==0||i%11<3?' ':'a';for(uint32_t i=n;i<2*n;i++)x[i]=i&3;
 #define RACE(name,call_w,call_k,per) {double b[2]={1e9,1e9};volatile uint64_t q=0;for(int r=0;r<60;r++)for(int k=0;k<2;k++){double t=now();for(int j=0;j<4;j++)q+=k?call_k:call_w;t=now()-t;if(t<b[k])b[k]=t;}printf("%-10s plain %.3f, with the abstraction %.3f ns per element, %.2f times\n",name,b[0]*1e6/4/(per),b[1]*1e6/4/(per),b[1]/b[0]);}
 #define F32(s) ((uint32_t(*)(const void*,size_t))dlsym(d,s))
 #define F64(s) ((uint64_t(*)(const void*,size_t))dlsym(d,s))
 #define F2(s) ((uint32_t(*)(const void*,size_t,uint64_t,uint64_t))dlsym(d,s))
 #define F1(s) ((uint32_t(*)(const void*,size_t,uint64_t))dlsym(d,s))
 RACE("map",F32("map_w")(x,n),F32("map_k")(x,n),n) RACE("words",F32("words_w")(s,n),F32("words_k")(s,n),n) RACE("fail",F32("fail_w")(s,n),F32("fail_k")(s,n),1) RACE("side",F64("side_w")(s,n),F64("side_k")(s,n),n)
 RACE("key",F2("key_w")(x,n/4,1ull<<60,3),F2("key_k")(x,n/4,1ull<<60,3),n/4) RACE("half",F1("half_w")(x,n/2,5),F1("half_k")(x,n/2,5),n/2) RACE("given",F32("given_w")(x,1),F32("given_k")(x,1),1)}
