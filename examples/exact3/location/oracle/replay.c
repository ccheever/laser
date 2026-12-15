#include "location.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint32_t read32(FILE *f) {
    uint32_t n;
    if (fread(&n,4,1,f)!=1) abort();
    return n;
}
static LaserSliceU8 bytes(FILE *f) {
    uint32_t n=read32(f);
    uint8_t *ptr=malloc((size_t)n+1);
    if (fread(ptr,1,n,f)!=n) abort();
    ptr[n]=0;
    return (LaserSliceU8){ptr,n};
}
static void show(uint32_t *a,uint32_t p) {
    if (p) for(uint32_t i=0;i<a[p] && i<150;i++) putchar(a[p+1+i]);
}
int main(int argc,char **argv) {
    FILE *f=fopen(argv[1],"rb");
    if(!f) return 2;
    FILE *usage=argc==3 && !strcmp(argv[2],"all") ? fopen("usage.bin","wb") : NULL;
    uint32_t capacity=8000000, retries=0;
    uint32_t *a=calloc(capacity,sizeof *a);
    if (!a) return 2;
    uint32_t counts[128]={0}, failures[128]={0},total=0,bad=0,op;
    while (fread(&op,4,1,f)==1) {
        uint32_t status=read32(f),code=read32(f),answer=0;
        LaserSliceU8 fields[5];
        for(int i=0;i<5;i++) fields[i]=bytes(f);
        if(op>=128) abort();
        if(argc==2 || strstr(argv[2],"all") || atoi(argv[2])==(int)op) {
            uint32_t st;
            for (;;) {
                st=laser_loc_compare((LaserMutSliceU32){a,capacity},op,status,code,fields[0],fields[1],fields[2],fields[3],fields[4],&answer);
                // Only a reported short loan can retry. Never mask a trap or mismatch.
                if (st || answer!=1 || !a[1] || capacity>UINT32_MAX/2) break;
                if (getenv("LOC_SWEEP")) return 1;
                capacity*=2;
                free(a);
                a=calloc(capacity,sizeof *a);
                if (!a) return 2;
                retries++;
            }
            if(usage) fwrite(a,4,1,usage);
            counts[op]++;
            if(st || answer) {
                if(failures[op]++<2) {
                    printf("FAIL #%u op=%u trap=%u mismatch=%u raw=%.160s cfg=%.320s expected=%u %.150s actual=%u ",total,op,st,answer,fields[0].ptr,fields[2].ptr,code,fields[3].ptr,a[2]);
                    if(!st) {show(a,a[3]);printf(" / ");show(a,a[4]);}
                    puts("");
                }
                if (getenv("LOC_SWEEP")) return 1;
                bad++;
            }
        }
        for(int i=0;i<5;i++) free((void*)fields[i].ptr);
        total++;
    }
    uint32_t replayed=0;
    for(unsigned i=0;i<128;i++) if(counts[i]){
        printf("op %u %u matched %u failed\n",i,counts[i]-failures[i],failures[i]);
        replayed+=counts[i];
    }
    printf("vectors %u matched %u failed\n",replayed-bad,bad);
    printf("capacity retries %u\n",retries);
    if(usage) fclose(usage);
    fclose(f);free(a);
    return bad || replayed==0;
}
