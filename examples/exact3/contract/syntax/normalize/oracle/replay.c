// Native mutation replay of the same little-endian loans as wasm.js.
#include "abi/norm.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static void *loan(const unsigned char **p, size_t n) {
    void *s = malloc(n + 1);
    memcpy(s, *p, n);
    *p += n;
    return s;
}
static int compare(const unsigned char *p) {
    uint32_t h[12];
    memcpy(h, p, sizeof h);
    p += sizeof h;
    uint32_t *n = h + 2;
    uint32_t work = 256;
    for (int i=0; i<10; i++) work += n[i];
    work *= 10;
    uint32_t w[] = {4,8,4,4,1};
    void *src[5], *dst[5];
    for (int i=0; i<5; i++) {
        src[i] = loan(&p, w[i]*n[i]);
        dst[i] = calloc(n[i+5]+1,w[i]);
    }
    uint64_t *a = calloc(work,8);
    uint8_t *k = calloc(n[7]/2+1,1);
    uint32_t d[8]={0}, status=0;
    uint32_t rc=laser_cs_normalize_merged(n[0]/4-1,
        (LaserSliceU32){src[0],n[0]},(LaserSliceU64){src[1],n[1]},
        (LaserSliceU32){src[2],n[2]},(LaserSliceU32){src[3],n[3]},
        (LaserSliceU8){src[4],n[4]},(LaserMutSliceU64){a,work},
        (LaserMutSliceU32){dst[0],n[5]},(LaserMutSliceU64){dst[1],n[6]},
        (LaserMutSliceU32){dst[2],n[7]},(LaserMutSliceU8){k,n[7]/2},
        (LaserMutSliceU32){dst[3],n[8]},(LaserMutSliceU8){dst[4],n[9]},
        (LaserMutSliceU32){d,8},&status);
    uint32_t expect[]={n[5]/4,n[6],n[7]/2,n[8],n[9],h[0],h[1]};
    if(rc || status!=(h[1]!=UINT32_MAX) || memcmp(d,expect,sizeof expect)) return 1;
    for(int i=0;i<5;i++){
        size_t bytes=n[i+5]*w[i];
        if(memcmp(dst[i],p,bytes)) return 1;
        p+=bytes;
        free(dst[i]);
        free(src[i]);
    }
    free(a);
    free(k);
    return 0;
}
int main(int argc,char **argv){
    _Bool passed=0;
    if(laser_test_cs_norm_limits(&passed) || !passed) return 1;
    FILE *f=fopen(argv[1],"rb");
    uint32_t n=0, count=0;
    while(fread(&n,4,1,f)){
        unsigned char *b=malloc(n);
        if(fread(b,1,n,f)!=n || compare(b)){
            fprintf(stderr,"mismatch %u\n",count+1);
            return 1;
        }
        free(b);
        count++;
    }
    fclose(f);
    printf("%u native replays passed\n",count);
    return !count;
}
