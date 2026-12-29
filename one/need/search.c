#include <arm_neon.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef uint8_t u8; typedef int32_t i32;
static inline u8 fold(u8 b,int ic){return ic&&(u8)(b-65)<26?b+32:b;}
// As in grep_tui.ibx.ts
__attribute__((noinline)) i32 plain(const u8*b,i32 n,const u8*p,i32 m,int ic,i32*out,i32 cap){
  if(n<m)return 0; u8 first=fold(p[0],ic); i32 line=1,last=0,hits=0,lim=n-m;
  for(i32 i=0;i<=lim;i++){ u8 c=b[i]; if(c==10)line++; else if(line!=last&&fold(c,ic)==first){ int ok=1; for(i32 j=1;j<m;j++) if(i+j>=n||fold(b[i+j],ic)!=fold(p[j],ic)){ok=0;break;} if(ok){ if(hits<cap)out[hits]=line; hits++; last=line; } } }
  return hits; }
static inline uint8x16_t vfold(uint8x16_t v,int ic){ return ic? vorrq_u8(v,vandq_u8(vcltq_u8(vsubq_u8(v,vdupq_n_u8(65)),vdupq_n_u8(26)),vdupq_n_u8(32))):v; }
// The block: 16 turns in which no place has the first two letters of the needle. It counts the line ends, or gives up having changed nothing.
__attribute__((noinline)) i32 block(const u8*b,i32 n,const u8*p,i32 m,int ic,i32*out,i32 cap){
  if(n<m)return 0; u8 first=fold(p[0],ic); i32 line=1,last=0,hits=0,lim=n-m,i=0;
  uint8x16_t f=vdupq_n_u8(first), s=vdupq_n_u8(m>1?fold(p[1],ic):0);
  while(i<=lim){
    while(m>1&&lim-i>=16){ uint8x16_t v=vld1q_u8(b+i),w=vld1q_u8(b+i+1);
      if(vmaxvq_u8(vandq_u8(vceqq_u8(vfold(v,ic),f),vceqq_u8(vfold(w,ic),s))))break;
      line+=vaddvq_u8(vandq_u8(vceqq_u8(v,vdupq_n_u8(10)),vdupq_n_u8(1))); i+=16; }
    // the plain loop for 16 turns, then blocks again
    for(i32 e=i+16;i<e&&i<=lim;i++){ u8 c=b[i]; if(c==10)line++; else if(line!=last&&fold(c,ic)==first){ int ok=1; for(i32 j=1;j<m;j++) if(i+j>=n||fold(b[i+j],ic)!=fold(p[j],ic)){ok=0;break;} if(ok){ if(hits<cap)out[hits]=line; hits++; last=line; } } } }
  return hits; }
static double now(){struct timespec t;clock_gettime(CLOCK_PROCESS_CPUTIME_ID,&t);return t.tv_sec*1e3+t.tv_nsec/1e6;}
int cmp(const void*a,const void*b){double x=*(double*)a,y=*(double*)b;return (x>y)-(x<y);}
int main(int c,char**v){ static u8*f[9999]; static i32 l[9999]; int k=0; long tot=0; char path[4096];
  while(fgets(path,4096,stdin)&&k<9999){ path[strcspn(path,"\n")]=0; FILE*h=fopen(path,"rb"); fseek(h,0,2); l[k]=ftell(h); rewind(h); f[k]=malloc(l[k]+1); fread(f[k],1,l[k],h); fclose(h); tot+=l[k++]; }
  const char*nd[]={"export function compute_","TOKEN_BUDGET_GUARD","retryWithBackoff"}; int ic[]={0,1,0}; static i32 o1[64],o2[64];
  i32(*fn[])(const u8*,i32,const u8*,i32,int,i32*,i32)={plain,block,plain}; double t[3][41]; long h[3]={0};
  for(int a=0;a<k;a++)for(int q=0;q<3;q++){ memset(o1,0,256);memset(o2,0,256); i32 x=plain(f[a],l[a],(u8*)nd[q],strlen(nd[q]),ic[q],o1,64),y=block(f[a],l[a],(u8*)nd[q],strlen(nd[q]),ic[q],o2,64); if(x!=y||memcmp(o1,o2,256)){printf("DIFFERENT\n");return 1;} }
  for(int r=0;r<41;r++)for(int z=0;z<3;z++){ int w=(z+r)%3; double s=now(); long g=0; for(int a=0;a<k;a++)for(int q=0;q<3;q++) g+=fn[w](f[a],l[a],(u8*)nd[q],strlen(nd[q]),ic[q],o1,64); t[w][r]=now()-s; h[w]=g; }
  for(int w=0;w<3;w++)qsort(t[w],41,8,cmp);
  printf("%d files, %ld bytes, %ld hits; plain %.3f ms, block %.3f ms, plain again %.3f ms\n",k,tot,h[0],t[0][20],t[1][20],t[2][20]); }
