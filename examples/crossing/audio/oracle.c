// @ref LLP 0049.016#decision-before-measurement — the reference physically
// moves the last C samples into chronological order. It never clips in i32.
#include "api.h"
#include <stdio.h>
#include <stdlib.h>

static _Alignas(64) U samples[SPACE], storage[SPACE];
static U saved[SPACE], snapshot[SPACE], recent[MAX_CAP], rotated[MAX_CAP];
static Wide reads, blocks, rejected;
static U state;
static U random_word(void) {
    state=1664525u*state+1013904223u;
    return state^(state>>16);
}

static U sample(U j,U limit) {
    static const U special[]={0,1,UINT32_MAX,0x7fffffff,0x80000000,0x80000001,0x7ffffffe};
    switch (j%23) {
        case 0: case 1: case 2: case 3: case 4: case 5: case 6: return special[j%23];
        case 7: return limit;
        case 8: return limit+1;
        case 9: return limit-1;
        case 10: return 0u-limit;
        case 11: return 1u-limit;
        case 12: return 0u-limit-1;
        case 13: case 14: return random_word()%33554433u-16777216u;
        default: return random_word();
    }
}

static void append(Read s,U c,U limit) {
    memmove(recent,recent+s.len,(c-s.len)*sizeof(U));
    for (U j=0;j<s.len;++j) {
        int64_t v=s.ptr[j];
        if (v>INT32_MAX) v-=INT64_C(4294967296);
        if (v>limit) v=limit;
        if (v<-(int64_t)limit) v=-(int64_t)limit;
        recent[c-s.len+j]=(U)v;
    }
}

static void inspect(const Arm *a,Write h,U p) {
    memcpy(snapshot,storage,sizeof storage);
    for (U age=0;age<h.len;++age) {
        Wide got=UINT64_MAX;
        U status=a->peek((Read){h.ptr,h.len},p,age,&got);
        if (status || got!=recent[h.len-1-age]) {
            fprintf(stderr,"%s: cap=%u cursor=%u age=%u expected=%u got=%llu status=%u\n",
                    a->name,h.len,p,age,recent[h.len-1-age],(unsigned long long)got,status);
            abort();
        }
        ++reads;
    }
    assert(!memcmp(snapshot,storage,sizeof storage));
}

static void guards(U offset,U c,U fill) {
    for (U i=0;i<offset;++i) assert(storage[i]==fill);
    for (U i=offset+c;i<SPACE;++i) assert(storage[i]==fill);
}

static void stream(const Arm *a,U c,U offset,U fill,U seed) {
    Write h={storage+offset,c};
    state=seed;
    for (U i=0;i<SPACE;++i) storage[i]=fill;
    memset(recent,0,sizeof recent);
    U p=UINT32_MAX;
    assert(!a->clear(h,&p) && p==0);
    guards(offset,c,fill);
    inspect(a,h,p);
    for (U step=0;step<28;++step) {
        static const U caps[]={0,1,MAX_LIMIT,255,65535,MAX_LIMIT-1};
        U limit=step<6 ? caps[step] : random_word()%(MAX_LIMIT+1);
        U n=32*(1+random_word()%(c/32));
        // First observe a mix of untouched and overwritten tiles.
        if (step==0) { n=32; limit=MAX_LIMIT; }
        if (step==3) n=c;
        if (step==1) n=32;
        if (step==2) n=c-32 ? c-32 : c;
        if (step==3 || step%5==4) {
            // Reposition after a successful push. A valid caller is allowed
            // to choose another write point. Rotate the chronological oracle.
            U q=step==3 ? c-32 : 32*(random_word()%(c/32));
            for (U i=0;i<c;++i) rotated[i]=recent[(i+q+c-p)%c];
            memcpy(recent,rotated,c*sizeof(U));
            p=q;
            inspect(a,h,p);
        }
        U start=4*(1+(step%4));
        for (U i=0;i<n;++i) samples[start+i]=sample(i+step,limit);
        Read s={samples+start,n};
        append(s,c,limit);
        memcpy(saved,samples,sizeof samples);
        U next=UINT32_MAX;
        assert(!a->push(s,h,p,limit,&next) && next==(p+n)%c);
        p=next;
        assert(!memcmp(saved,samples,sizeof samples));
        guards(offset,c,fill);
        memset(samples,0xff,sizeof samples);
        inspect(a,h,p);
        ++blocks;
    }
}

static void bad(const Arm *a) {
    U out=7;
    Wide value=7;
    U *base=storage+4;
    assert(!a->clear((Write){base,64},&out) && !out);
    for (U i=0;i<96;++i) samples[i]=sample(i,7);
    assert(!a->push((Read){samples,64},(Write){base,64},32,7,&out) && out==32);
    memcpy(saved,samples,sizeof samples);
    memcpy(snapshot,storage,sizeof storage);
    // Reject every nonzero low-five-bit pattern independently.
    for (U j=1;j<32;++j) {
        Write odd={base,32+j};
        out=0;
        assert(!a->clear(odd,&out) && out==UINT32_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        out=0;
        assert(!a->push((Read){samples,32},odd,0,1,&out) && out==UINT32_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        value=0;
        assert(!a->peek((Read){base,32+j},0,0,&value) && value==UINT64_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        out=0;
        assert(!a->push((Read){samples,32+j},(Write){base,64},0,1,&out) && out==UINT32_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        out=0;
        assert(!a->push((Read){samples,32},(Write){base,64},j,1,&out) && out==UINT32_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        value=0;
        assert(!a->peek((Read){base,64},j,0,&value) && value==UINT64_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        rejected+=6;
    }
    static const U invalid[]={0,1,2,16,30,31,33,34,48,65534,65535,65537,65568};
    for (U i=0;i<sizeof invalid/sizeof *invalid;++i) {
        U c=invalid[i];
        U *p=c ? base : NULL;
        out=0;
        assert(!a->clear((Write){p,c},&out) && out==UINT32_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        out=0;
        assert(!a->push((Read){samples,32},(Write){p,c},0,1,&out) && out==UINT32_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        value=0;
        assert(!a->peek((Read){p,c},0,0,&value) && value==UINT64_MAX);
        assert(!memcmp(snapshot,storage,sizeof storage));
        rejected+=3;
    }
    // A zero-length slice can also have a non-null base.
    out=0;
    assert(!a->clear((Write){base,0},&out) && out==UINT32_MAX);
    assert(!memcmp(snapshot,storage,sizeof storage));
    out=0;
    assert(!a->push((Read){samples,0},(Write){base,64},0,1,&out) && out==UINT32_MAX);
    assert(!memcmp(snapshot,storage,sizeof storage));
    value=0;
    assert(!a->peek((Read){base,0},0,0,&value) && value==UINT64_MAX);
    assert(!memcmp(snapshot,storage,sizeof storage));
    rejected+=3;
    static const U args[][3]={
        {2,0,1},{16,0,1},{30,0,1},{34,0,1},{48,0,1},
        {32,2,1},{32,16,1},{32,30,1},{32,34,1},{32,48,1},
        {0,0,1},{1,0,1},{31,0,1},{33,0,1},{96,0,1},{65568,0,1},{32,1,1},
        {32,64,1},{32,UINT32_MAX,1},{32,32,MAX_LIMIT+1},{64,0,UINT32_MAX}
    };
    for (U i=0;i<sizeof args/sizeof *args;++i) {
        const U *r=args[i];
        out=0;
        assert(!a->push((Read){r[0]?samples:NULL,r[0]},(Write){base,64},r[1],r[2],&out));
        assert(out==UINT32_MAX && !memcmp(snapshot,storage,sizeof storage));
        ++rejected;
    }
    static const U queries[][2]={{2,0},{16,0},{30,0},{34,0},{48,0},{1,0},{64,0},{UINT32_MAX,0},{0,64},{32,UINT32_MAX}};
    for (U i=0;i<sizeof queries/sizeof *queries;++i) {
        value=0;
        assert(!a->peek((Read){base,64},queries[i][0],queries[i][1],&value));
        assert(value==UINT64_MAX && !memcmp(snapshot,storage,sizeof storage));
        ++rejected;
    }
    assert(!memcmp(saved,samples,sizeof samples));
}

void check(void) {
    static const U sizes[]={32,64,96,160,512,4096,65504,65536};
    for (U k=0;k<COUNT-1;++k) {
        for (U i=0;i<sizeof sizes/sizeof *sizes;++i) {
            stream(arms+k,sizes[i],4,0x55aa55aa,27+i);
            stream(arms+k,sizes[i],8,0xaa55aa55,27+i);
            stream(arms+k,sizes[i],12,17,27+i);
        }
        bad(arms+k);
    }
    printf("%u implementations, %llu accepted blocks, %llu sample reads, %llu rejections\n",
        (U)COUNT-1,(unsigned long long)blocks,(unsigned long long)reads,(unsigned long long)rejected);
}
