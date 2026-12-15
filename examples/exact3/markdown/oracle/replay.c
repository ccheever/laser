// Run the identical packed stream in forced-check sanitizer builds.
#include "md.h"
#include <stdio.h>
#include <stdlib.h>
int main(int argc, char **argv) {
    if (argc != 4) return 2;
    FILE *f = fopen(argv[1],"rb");
    if (!f || fseek(f,0,SEEK_END)) return 2;
    long n=ftell(f);
    if (n<=0 || n>UINT32_MAX) return 2;
    rewind(f);
    uint8_t *data=malloc(n);
    uint32_t words=strtoul(argv[2],NULL,10);
    uint32_t *work=calloc(words,sizeof(uint32_t));
    if (!data || !work || fread(data,1,n,f)!=(size_t)n) return 2;
    fclose(f);
    uint32_t failed=UINT32_MAX;
    uint32_t code=laser_md_replay((LaserSliceU8){data,n},(LaserMutSliceU8){(uint8_t *)work,4*words},&failed);
    free(work);
    free(data);
    if (code || failed) {
        printf("status %u failed case %u\n",code,failed);
        return 1;
    }
#ifdef MD_ENTRIES
    extern unsigned char visited[MD_ENTRIES];
    for (unsigned i=0;i<MD_ENTRIES;++i) putchar(visited[i]+48);
    putchar(10);
#endif
    printf("replayed %s vectors\n",argv[3]);
}
