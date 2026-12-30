#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <dlfcn.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_THREAD_CPUTIME_ID,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
int main(int c,char**v){void*l=dlopen(v[1],RTLD_NOW);uint32_t n=1<<13;uint8_t*x=malloc(n*16);for(uint32_t i=0;i<n*4;i++)((uint32_t*)x)[i]=(i*2654435761u)>>30;uint8_t key[16];memset(key,0xff,16);
 const char*T[]={"One","W","Half","Two","Odd","Three"},*E[]={"plain","m","f","w"},*K[]={"count","find","same"};
 for(int k=0;k<3;k++)for(int t=0;t<6;t++){printf("%-6s %-6s",K[k],T[t]);for(int e=0;e<4;e++){char s[64];sprintf(s,"%s_%s_%s",K[k],E[e],T[t]);uint32_t(*f)(void*,uint32_t,void*)=dlsym(l,s);if(!f){printf("           ");continue;}double b=1e9;volatile uint32_t q=0;for(int r=0;r<60;r++){double a=now();for(int j=0;j<32;j++)q+=f(x,n,key);a=now()-a;if(a<b)b=a;}printf(" %s %7.4f",E[e],b*1e6/32/n);}puts("");}}
