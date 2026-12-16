// Include from one native C11 translation unit beside Laser's markdown.h.
// The caller owns each non-null result until markdown_mac_free.
#ifndef EXACT_MARKDOWN_BRIDGE_H
#define EXACT_MARKDOWN_BRIDGE_H
#include "markdown.h"
#include <stdlib.h>
#include <string.h>

static inline char *markdown_mac_limit(const char *source, size_t len,
        uint32_t start, uint32_t end, const char *command, const char *argument,
        uint32_t limit) {
    _Static_assert(sizeof(size_t)==8, "native64 Markdown bridge");
    if ((!source && len) || !command || !argument) return NULL;
    if (!source) source="";
    MarkdownLoan p={0};
    uint32_t action=0;
    uint32_t *words=NULL;
    uint8_t *payload=NULL, *json=NULL;
    uint64_t **banks=NULL, *state=NULL;
    size_t capacity=0;
    char *result=NULL;
    if (laser_md_bridge_open(start,end,len,strlen(command),strlen(argument),limit,&p,&action))
        goto done;
    while (action) {
        if (action==1) {
            free(words);
            words=calloc(p.words,sizeof(*words));
            if (!payload) payload=malloc(p.payload ? p.payload : 1);
            if (!words || !payload) goto done;
            if (laser_md_bridge_direct(&p,
                    (LaserSliceU8){(const uint8_t *)source,(uint32_t)p.source},
                    (LaserSliceU8){(const uint8_t *)command,(uint32_t)p.command},
                    (LaserSliceU8){(const uint8_t *)argument,(uint32_t)p.argument},
                    (LaserMutSliceU8){payload,(uint32_t)p.payload},
                    (LaserMutSliceU32){words,p.words},&action)) goto done;
            continue;
        }
        if (action==9) {
            uint64_t taken=0;
            if (!laser_md_bridge_take(&p,&taken) && taken && taken==p.allocation) {
                result=(char *)json;
                json=NULL;
            }
            break;
        }
        uint64_t *page=NULL;
        if (action!=7) {
            free(words); words=NULL;
            free(payload); payload=NULL;
            if (p.bank>=capacity) {
                if (p.bank>=SIZE_MAX/sizeof(*banks)) goto done;
                size_t n=capacity ? 2*capacity : 8;
                if (n<=p.bank || n>SIZE_MAX/sizeof(*banks)) n=p.bank+1;
                uint64_t **more=realloc(banks,n*sizeof(*banks));
                if (!more) goto done;
                banks=more;
                while (capacity<n) banks[capacity++]=NULL;
            }
            if (!banks[p.bank]) banks[p.bank]=calloc(p.width,sizeof(*page));
            page=banks[p.bank];
            if (!page) goto done;
        }
        if (action>=2 && action<=5) {
            const char *field=action==2 ? source : action==4 ? command : argument;
            LaserSliceU8 part={(const uint8_t *)"",0};
            if (action!=3) part=(LaserSliceU8){(const uint8_t *)field+p.offset,p.count};
            if (laser_md_bridge_feed(&p,part,(LaserMutSliceU64){page,p.width},&action)) goto done;
        } else if (action==6) {
            if (!state) state=calloc(p.continuation,sizeof(*state));
            if (!state || laser_md_bridge_step(&p,(LaserMutSliceU64){state,p.continuation},
                    (LaserMutSliceU64){page,p.width},&action)) goto done;
        } else if (action==7 || action==8) {
            if (!json) json=malloc(p.allocation);
            if (!json || p.offset>=p.allocation) goto done;
            size_t n=p.allocation-p.offset;
            if (n>limit) n=limit;
            if (laser_md_bridge_copy(&p,(LaserSliceU32){words,words ? p.words : 0},
                    (LaserSliceU64){page,page ? p.width : 0},
                    (LaserMutSliceU8){json+p.offset,(uint32_t)n},&action)) goto done;
        } else goto done;
    }
done:
    free(words);
    free(payload);
    free(state);
    for (size_t i=0;i<capacity;i++) free(banks[i]);
    free(banks);
    free(json);
    return result;
}

static inline char *markdown_mac(const char *source, size_t len,
        uint32_t start, uint32_t end, const char *command, const char *argument) {
    return markdown_mac_limit(source,len,start,end,command,argument,UINT32_MAX);
}

static inline void markdown_mac_free(char *json) {
    free(json);
}
#endif
