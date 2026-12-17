// Generic native test adapter: no implementation of any user algorithm.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
extern uint64_t carry(const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t unfold(uint64_t*,uint32_t);
extern uint64_t compose(const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t);
extern uint64_t solve(const uint32_t*,uint32_t,const uint32_t*,uint32_t,const uint64_t*,uint32_t,const uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t*,uint32_t,uint64_t);
int main(int argc,char**argv) {
    if(argc!=3) return 2;
    FILE *f=fopen(argv[2],"rb"); if(!f) return 3;
    uint64_t limit=0; uint32_t sizes[6]={0};
    if(fread(&limit,8,1,f)!=1 || fread(sizes,4,6,f)!=6) return 4;
    void* p[6];
    for(int j=0;j<6;j++) {
        unsigned width=(!strcmp(argv[1],"solve")&&j<2)?4:8;
        p[j]=calloc(sizes[j]+1,width);
        if(!p[j] || fread(p[j],width,sizes[j],f)!=sizes[j]) return 5;
    }
    fclose(f); uint64_t r;
    if(!strcmp(argv[1],"carry")) r=carry(p[0],sizes[0],p[1],sizes[1],p[2],sizes[2],p[3],sizes[3]);
    else if(!strcmp(argv[1],"unfold")) r=unfold(p[0],sizes[0]);
    else if(!strcmp(argv[1],"compose")) r=compose(p[0],sizes[0],p[1],sizes[1],p[2],sizes[2]);
    else if(!strcmp(argv[1],"solve")) r=solve(p[0],sizes[0],p[1],sizes[1],p[2],sizes[2],p[3],sizes[3],p[4],sizes[4],p[5],sizes[5],limit);
    else return 6;
    fwrite(&r,8,1,stdout);
    for(int j=0;j<6;j++) { unsigned w=(!strcmp(argv[1],"solve")&&j<2)?4:8; fwrite(p[j],w,sizes[j],stdout); free(p[j]); }
    return 0;
}
