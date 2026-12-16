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
    uint32_t tag;
    uint64_t path, row[3], lines;
    uint8_t dst[8];
#define TEXT(x) (LaserSliceU8){(const uint8_t*)(x),sizeof(x)-1}
    if (laser_md_name(TEXT("heading"), &tag) || tag!=6 ||
        laser_md_argument(tag,1,1,TEXT("0001"),&tag) || tag!=262 ||
        laser_md_json_part(1,1,TEXT("\n"),(LaserMutSliceU8){dst,8},&tag) ||
        tag!=4 || dst[0]!=34 || dst[1]!=92 || dst[2]!=110 || dst[3]!=34 ||
        laser_md_path(0,TEXT("a.MOV"),&path) || laser_md_suffix(path,&tag) || tag!=1 ||
        laser_md_stage(TEXT("a\nb"),(LaserMutSliceU64){row,3},&lines) ||
        lines!=1 || row[0]!=97 || row[1]!=10 || row[2]!=98) return 1;
    uint32_t failed=UINT32_MAX;
    uint32_t code=laser_md_replay((LaserSliceU8){data,n},(LaserMutSliceU32){work,words},&failed);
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
