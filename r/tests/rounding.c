// What rt.h tells the prover about sums and products of floats, tried on numbers that lie close to where it would break.
#include <stdint.h>
#include <stdio.h>
#include <math.h>
#include <stdlib.h>
typedef uint64_t u64; static u64 s=88172645463325252u; static u64 nx(void){s^=s<<13;s^=s>>7;s^=s<<17;return s*0x9e3779b97f4a7c15u;}
#define T(t,w,abs,mk) static long go_##t(long n){ long bad=0; for(long i=0;i<n;i++){ union{t f;w u;}a,b; a.u=(w)mk; b.u=(w)mk; int k=nx()>>60; if(k<4)a.u=((union{t f;w u;}){.f=1}).u+(w)(nx()>>62)-1; if(k==5)b.u=a.u+(w)(nx()>>62)-1; if(k==6)b.f=(t)(nx()>>40);if(k==7)a.f=(t)((nx()>>40)/16777216.0); if(k==8){t q=a.f;a.f=b.f;b.f=q;}\
 t r=a.f*b.f,x=abs(a.f),y=abs(b.f),z=abs(r); if(!(r!=r||((x<=1?z<=y:z>=y)&&(y<=1?z<=x:z>=x)))){if(!bad++)printf("times %g %g\n",(double)a.f,(double)b.f);} r=a.f/b.f; z=abs(r); if(!(r!=r||((y>=1?z<=x:z>=x)&&(x<=y?z<=1:z>=1)))){if(!bad++)printf("over %g %g\n",(double)a.f,(double)b.f);} r=a.f+b.f; if(!(r!=r||((b.f>=0?r>=a.f:r<=a.f)&&(a.f>=0?r>=b.f:r<=b.f)))){if(!bad++)printf("plus %g %g\n",(double)a.f,(double)b.f);} r=a.f-b.f; if(!(r!=r||((b.f>=0?r<=a.f:r>=a.f)&&(a.f>=b.f?r>=0:r<=0)))){if(!bad++)printf("minus %g %g\n",(double)a.f,(double)b.f);} } return bad; }
T(double,u64,fabs,nx()) T(float,uint32_t,fabsf,(nx()>>32))
int main(void){ long a=go_double(30000000), b=go_float(30000000); printf("%ld %ld wrong\n",a,b); return a+b>0; }
