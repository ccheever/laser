#include "markdown_bridge.h"

char *md_client(const char *src, size_t n, uint32_t a, uint32_t b,
                const char *command, const char *argument, uint32_t limit) {
    if (limit==UINT32_MAX) return markdown_mac(src,n,a,b,command,argument);
    return markdown_mac_limit(src,n,a,b,command,argument,limit);
}

void md_client_free(char *p) {
    markdown_mac_free(p);
}

// Cut publication into one-byte calls, then try to transfer it twice.
int md_client_owner(void) {
    MarkdownLoan p={0};
    uint32_t action=0;
    uint64_t n=99;
    LaserSliceU8 empty={(const uint8_t *)"",0};
    LaserSliceU64 none={NULL,0};
    uint32_t w[4200]={0};
    if (laser_md_bridge_open(0,0,0,0,0,UINT32_MAX,&p,&action) || action!=1 ||
        p.words!=4096 || p.op!=14 || p.payload!=0) return 1;
    if (laser_md_bridge_take(&p,&n) || n!=0) return 2;
    if (laser_md_bridge_direct(&p,empty,empty,empty,(LaserMutSliceU8){NULL,0},
                               (LaserMutSliceU32){w,4096},&action) || action!=7) return 3;
    uint8_t out[256];
    memset(out,0x55,sizeof(out));
    if (p.allocation<2 || p.allocation>=sizeof(out)) return 4;
    LaserSliceU32 words={w,p.words};
    for (size_t i=0;i<p.allocation;i++) {
        if (laser_md_bridge_take(&p,&n) || n!=0 || p.offset!=i) return 5;
        if (laser_md_bridge_copy(&p,words,none,(LaserMutSliceU8){out+i,1},&action)) return 6;
        if (action!=(i+1==p.allocation ? 9 : 7)) return 7;
    }
    if (out[p.allocation]!=0x55 || out[p.allocation-1]!=0 || out[0]!='{') return 8;
    if (laser_md_bridge_take(&p,&n) || n!=p.allocation || p.phase!=10) return 9;
    if (laser_md_bridge_take(&p,&n) || n!=0) return 10;
    if (laser_md_bridge_copy(&p,words,none,(LaserMutSliceU8){out,1},&action) || action) return 11;
    if (laser_md_bridge_open(UINT32_MAX,0,UINT64_C(1)<<32,0,0,UINT32_MAX,&p,&action) ||
        action!=2 || p.op!=13 || p.width!=1048576 || p.count!=1048448 || p.bank!=0) return 12;
    if (laser_md_bridge_open(1,2,0,10,UINT32_MAX,UINT32_MAX,&p,&action) ||
        action!=3 || p.op!=9 || p.payload!=UINT64_C(4294967308)) return 13;
    if (laser_md_bridge_open(1,2,0,0,0,0,&p,&action) || action) return 14;
    const uint64_t max_words=UINT64_MAX/8;
    if (laser_md_bridge_open(0,0,0,max_words,0,UINT32_MAX,&p,&action) || action!=3) return 15;
    if (laser_md_bridge_open(0,0,0,max_words+1,0,UINT32_MAX,&p,&action) || action) return 16;
    if (laser_md_bridge_open(0,0,0,0,0,8,&p,&action) || action!=1 || p.width!=8) return 17;
    if (laser_md_bridge_direct(&p,empty,empty,empty,(LaserMutSliceU8){NULL,0},
                               (LaserMutSliceU32){w,4095},&action) || action) return 18;
    LaserSliceU8 extra={(const uint8_t *)"x",1};
    if (laser_md_bridge_direct(&p,extra,empty,empty,(LaserMutSliceU8){NULL,0},
                               (LaserMutSliceU32){w,4096},&action) || action) return 19;
    uint64_t page[8]={0};
    LaserMutSliceU64 full={page,8};
    if (laser_md_bridge_feed(&p,empty,full,&action) || action) return 20;
    if (laser_md_bridge_open(0,0,9,0,2,8,&p,&action) || action!=2 || p.count!=8) return 21;
    LaserSliceU8 part={(const uint8_t *)"x\nyy\nzzz",8};
    if (laser_md_bridge_feed(&p,part,(LaserMutSliceU64){page,7},&action) || action) return 22;
    if (laser_md_bridge_feed(&p,part,full,&action) || action!=2 || p.lines!=2 || p.count!=1) return 23;
    if (laser_md_bridge_feed(&p,extra,full,&action) || action!=5 || p.lines!=2 || p.count!=2) return 24;
    page[2]=77;
    if (laser_md_bridge_feed(&p,(LaserSliceU8){(const uint8_t *)"ab",2},full,&action) ||
        action!=6 || page[2]!=77 || p.lines!=2) return 25;
    if (laser_md_bridge_open(0,0,0,0,0,8,&p,&action) || action!=1) return 26;
    if (laser_md_bridge_direct(&p,empty,empty,empty,(LaserMutSliceU8){NULL,0},
                               (LaserMutSliceU32){w,4096},&action) || action!=7) return 27;
    if (laser_md_bridge_copy(&p,words,none,(LaserMutSliceU8){out,0},&action) || action) return 28;
    w[w[2]]=0;
    if (laser_md_bridge_copy(&p,words,none,(LaserMutSliceU8){out,1},&action) || action) return 29;
    if (laser_md_bridge_take(&p,&n) || n) return 30;
    return 0;
}

#ifdef MD_CHECK_MAIN
int main(void) {
    int status=md_client_owner();
    if (status) return status;
    const char *text="**one** \xf0\x9f\x8c\xb1";
    char *a=markdown_mac(text,strlen(text),2,4,"","");
    char *b=markdown_mac_limit(text,strlen(text),2,4,"","",1);
    if (!a || !b || a==b || strcmp(a,b)) return 31;
    markdown_mac_free(a);
    if (!strlen(b)) return 32;
    markdown_mac_free(b);
    for (unsigned i=1;i<=16;i++) {
        char *s=markdown_mac_limit(text,strlen(text),0,1,"link","https://x",i);
        if (!s || !strstr(s,"https://x")) return 33;
        markdown_mac_free(s);
        if (markdown_mac_limit("xx\xff",3,0,0,"link","",i)) return 34;
    }
    return 0;
}
#endif
