// @ref LLP 0049.009#comparison — observe physical and logical state at every boundary.
#include "abi.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef W Lookup(W *, const N *, N, W *, N);
typedef W Clone(W *, W *, N);
typedef struct {
    const char *name;
    __typeof__(idx_init) *init;
    __typeof__(idx_give) *give;
    __typeof__(idx_drop) *drop;
    __typeof__(idx_feed) *feed, *fast;
    __typeof__(idx_dump) *dump;
    __typeof__(idx_mix) *mix;
    __typeof__(idx_digest) *digest;
    Lookup *lookup;
    __typeof__(idx_dump) *take;
    Clone *clone;
} Api;
#include "apis.h"

enum { ENTRIES = sizeof(arms)/sizeof(*arms), MAX = 65536, BATCH = 8192 };
static const W poison = UINT64_C(0xaced0000badbad35);
static const Api *active;
static unsigned step;
static W seed = 0x91c79e946def;
static W random_word(void) {
    seed ^= seed << 13;
    seed ^= seed >> 7;
    seed ^= seed << 17;
    return seed;
}

#define REQUIRE(condition) do { if (!(condition)) { \
    fprintf(stderr,"%s layout=%d step=%u line=%d failed %s\n",active->name,COLUMN,step,__LINE__,#condition); \
    exit(1); } } while (0)

typedef struct { W *address; W size; } Region;
typedef struct {
    Region live[8];
    W attempts, releases, fail, bytes, peak;
    W sizes[8], freed[8], acquired[8];
} Hooks;
static Hooks host;

static Region *find(W *address) {
    for (int i=0; i<8; i++) if (host.live[i].address==address) return &host.live[i];
    REQUIRE(0);
    return NULL;
}

W *lease(W size) {
    REQUIRE(size>0 && size<=2*MAX);
    W i=host.attempts++ % 8;
    host.sizes[i]=size;
    if (host.attempts==host.fail) return NULL;
    Region *r=find(NULL);
    W *base=malloc((size+2)*sizeof(W));
    REQUIRE(base);
    base[0]=base[size+1]=poison;
    memset(base+1,0xa5,size*sizeof(W));
    r->address=base+1;
    r->size=size;
    host.acquired[i]=(W)(uintptr_t)r->address;
    host.bytes+=size*8;
    if (host.peak<host.bytes) host.peak=host.bytes;
    return r->address;
}

static void guards(Region *r) {
    REQUIRE(r->address[-1]==poison && r->address[r->size]==poison);
}

void release(W *p) {
    REQUIRE(p);
    Region *r=find(p);
    guards(r);
    host.freed[host.releases++%8]=(W)(uintptr_t)p;
    host.bytes-=8*r->size;
    free(p-1);
    *r=(Region){0};
}

// The reference is a list of live entries, independent of the physical buckets.
// A lookup table maps a key to one plus its position in that list.
typedef struct {
    W state[4], address[2];
    N n, used;
    N position[MAX], key[MAX];
    W total[MAX], count[MAX];
} Model;

static void check_state(Model *r) {
    if (!r->n) {
        for (int i=0;i<4;i++) REQUIRE(r->state[i]==0);
        return;
    }
    W *data=(W*)(uintptr_t)r->address[0],*order=(W*)(uintptr_t)r->address[1];
    REQUIRE(r->state[0]==r->address[0] && r->state[1]==r->address[1]);
    REQUIRE(find(data)->size==2*r->n && find(order)->size==r->n);
    guards(find(data));
    guards(find(order));
    REQUIRE(r->state[2]==r->n && r->state[3]==r->used);
    for (N i=0;i<r->used;i++) REQUIRE(order[i]==r->key[i]);
    for (N k=0;k<r->n;k++) {
        N at=r->position[k];
        REQUIRE(data[COLUMN ? k : 2*k]==(at ? r->total[at-1] : 0));
        REQUIRE(data[COLUMN ? r->n+k : 2*k+1]==(at ? r->count[at-1] : 0));
    }
}

static void observe(Model *r,Model *s) {
    check_state(r);
    check_state(s);
    REQUIRE(host.bytes==24ULL*(r->n+s->n));
    REQUIRE(host.attempts==0 && host.releases==0);
}

static void start_call(void) {
    step++;
    host.attempts=host.releases=host.fail=0;
}

static void expect_release(Model *r,W index) {
    REQUIRE(host.freed[index]==r->address[1]);
    REQUIRE(host.freed[index+1]==r->address[0]);
}

static void acquired(Model *r,N n,N failure) {
    REQUIRE(host.attempts==(failure==1 ? 1 : 2));
    REQUIRE(host.sizes[0]==2*n);
    if (failure!=1) REQUIRE(host.sizes[1]==n);
    if (failure) {
        REQUIRE(host.releases==(failure==2));
        if (failure==2) REQUIRE(host.freed[0]==host.acquired[0]);
    } else {
        r->n=n;
        r->address[0]=host.acquired[0];
        r->address[1]=host.acquired[1];
    }
}

static void init(Model *r,N n,N failure) {
    start_call();
    host.fail=failure;
    W got=active->init(r->state,n);
    if (r->n || !n || n>MAX) {
        REQUIRE(got==2 && !host.attempts && !host.releases);
    } else {
        REQUIRE(got==!failure);
        acquired(r,n,failure);
        if (!failure) REQUIRE(!host.releases);
    }
    check_state(r);
}

static void forget(Model *r) {
    for (N i=0;i<r->used;i++) r->position[r->key[i]]=0;
    r->n=0;
    r->used=0;
    r->address[0]=r->address[1]=0;
}

static void drop(Model *r) {
    start_call();
    REQUIRE(active->drop(r->state)==!!r->n);
    REQUIRE(host.attempts==0 && host.releases==(r->n ? 2 : 0));
    if (r->n) expect_release(r,0);
    forget(r);
    check_state(r);
}

static void copy_model(Model *dst,const Model *src) {
    dst->n=src->n;
    dst->used=src->used;
    for (N i=0;i<src->used;i++) {
        dst->key[i]=src->key[i];
        dst->position[src->key[i]]=i+1;
        dst->total[i]=src->total[i];
        dst->count[i]=src->count[i];
    }
}

static void give(Model *dst,Model *src) {
    start_call();
    int ok=!dst->n && src->n;
    REQUIRE(active->give(dst->state,src->state)==(W)ok);
    if (ok) {
        copy_model(dst,src);
        memcpy(dst->address,src->address,sizeof(dst->address));
        forget(src);
    }
    observe(dst,src);
}

static void clone(Model *dst,Model *src,N failure,N cancel) {
    if (!active->clone) return;
    start_call();
    host.fail=failure;
    W got=active->clone(dst->state,src->state,cancel);
    if (dst->n || !src->n) {
        REQUIRE(got==2 && !host.attempts && !host.releases);
    } else {
        REQUIRE(got==(failure ? 0u : cancel ? 3u : 1u));
        acquired(dst,src->n,failure);
        if (!failure && cancel) {
            REQUIRE(host.releases==2);
            expect_release(dst,0);
            forget(dst);
        } else if (!failure) {
            REQUIRE(!host.releases);
            copy_model(dst,src);
        }
    }
    check_state(dst);
    check_state(src);
    REQUIRE(host.bytes==24ULL*(dst->n+src->n));
}

static N key[BATCH], original[BATCH];
static W amount[BATCH], old[BATCH], out[BATCH+2], expected[BATCH+2];

static void inputs(Model *r,N m,N invalid) {
    N n=r->n ? r->n : 9;
    for (N i=0;i<m;i++) {
        key[i]=original[i]=i==invalid ? (random_word()&1 ? n : UINT32_MAX) :
            i%4==0 ? n-1 : (N)(random_word()%n);
        amount[i]=old[i]=i%7==0 ? 0 : i%5==0 ? UINT64_MAX : random_word();
    }
}

static void feed(Model *r,N m,N k,int fast) {
    start_call();
    W want=UINT64_MAX;
    if (r->n && m==k) {
        want=0;
        while (want<m && key[want]<r->n) {
            N id=key[want];
            if (!r->position[id]) {
                N j=r->used++;
                r->key[j]=id;
                r->position[id]=j+1;
                r->total[j]=r->count[j]=0;
            }
            N pos=r->position[id]-1;
            r->count[pos]++;
            r->total[pos]+=amount[want++];
        }
    }
    W got=(fast?active->fast:active->feed)(r->state,key,m,amount,k);
    REQUIRE(got==want && !host.attempts && !host.releases);
    REQUIRE(!memcmp(original,key,m*sizeof(N)) && !memcmp(old,amount,k*sizeof(W)));
    check_state(r);
}

static void readback(Model *r,N cap,N m,int kind) {
    if ((kind==1 && !active->lookup) || (kind==2 && !active->take)) return;
    start_call();
    REQUIRE(cap<=BATCH);
    for (N i=0;i<cap+2;i++) out[i]=expected[i]=poison^i;
    W want=UINT64_MAX, got;
    if (kind==1) {
        if (r->n && cap>=m) {
            want=0;
            while (want<m && key[want]<r->n) {
                N pos=r->position[key[want]];
                expected[1+want++]=pos ? r->total[pos-1]+r->count[pos-1] : 0;
            }
        }
        got=active->lookup(r->state,key,m,out+1,cap);
        REQUIRE(!memcmp(original,key,m*sizeof(N)));
    } else {
        if (r->n) {
            want=cap/3<r->used ? cap/3 : r->used;
            for (N i=0;i<want;i++) {
                N pos=kind==2 ? --r->used : i;
                expected[3*i+1]=r->key[pos];
                expected[3*i+2]=r->total[pos];
                expected[3*i+3]=r->count[pos];
                if (kind==2) r->position[r->key[pos]]=0;
            }
        }
        got=(kind==2 ? active->take : active->dump)(r->state,out+1,cap);
    }
    REQUIRE(got==want && !host.attempts && !host.releases);
    REQUIRE(!memcmp(out,expected,(cap+2)*sizeof(W)));
    check_state(r);
}

static void digest(Model *r) {
    start_call();
    W h=random_word(), want=r->n ? h : UINT64_MAX;
    for (N i=0;i<r->used;i++) want=((want+r->total[i])^r->key[i])+r->count[i];
    REQUIRE(active->digest(r->state,h)==want && !host.attempts && !host.releases);
    check_state(r);
}

static Model a, b;

static void verify(const Api *implementation) {
    active=implementation;
    seed=0x91c79e946def;
    step=0;
    host=(Hooks){0};
    for (int i=0;i<1024;i++) {
        W x=random_word(),y=random_word();
        REQUIRE(active->mix(x,y)==(x^y));
    }
    for (int i=0;i<32;i++) {
        inputs(&a,(N)i,UINT32_MAX);
        feed(&a,(N)i,(N)i,i&1);
        readback(&a,(N)i,(N)i,i%3);
        digest(&a);
    }
    clone(&b,&a,0,0);
    give(&b,&a);
    drop(&a);
    init(&a,0,0);
    init(&a,MAX+1,0);
    init(&a,UINT32_MAX,0);
    for (N trial=0;trial<54;trial++) {
        N n=trial==53 ? MAX : trial<8 ? trial+1 : (N)(random_word()%257)+1;
        init(&a,n,1);
        init(&a,n,2);
        init(&a,n,0);
        init(&a,n,2);
        init(&b,4,0);
        give(&b,&a);
        clone(&b,&a,0,0);
        drop(&b);
        for (N i=0;i<24;i++) {
            N m=i<9 ? i : i==23 ? BATCH : (N)(random_word()%192);
            N bad=i%4==1 ? m/2 : i%4==2 ? 0 : i%4==3 ? m-1 : UINT32_MAX;
            inputs(&a,m,bad);
            if (i%5==0 && m) feed(&a,m,m-1,i&1);
            feed(&a,m,m,(i+trial)&1);
            digest(&a);
            readback(&a,i<9 ? i : 3*a.used+1>BATCH ? BATCH : 3*a.used+1,m,0);
            readback(&a,i%6==0 && m ? m-1 : m+1-(m==BATCH),m,1);
            if (i==11 || i==22) {
                give(&b,&a);
                drop(&a);
                digest(&b);
                give(&a,&b);
            }
            if (i==12) {
                clone(&b,&a,1,0);
                clone(&b,&a,2,1);
                clone(&b,&a,0,9);
                clone(&b,&a,0,0);
                if (!active->clone) init(&b,n,0);
                inputs(&b,16,UINT32_MAX);
                feed(&b,16,16,0);
                check_state(&a);
            }
            if (i%4==0) readback(&a,i,m,2);
            check_state(&b);
            REQUIRE(host.bytes==24ULL*(a.n+b.n));
        }
        readback(&a,BATCH,0,2);
        digest(&a);
        inputs(&a,23,UINT32_MAX);
        feed(&a,23,23,1);
        digest(&a);
        drop(&b);
        drop(&a);
        drop(&a);
        REQUIRE(!host.bytes);
    }
    fprintf(stderr,"%s verified steps=%u mix=1024 peak=%llu lookup=%d take=%d clone=%d\n",
        active->name,step,(unsigned long long)host.peak,!!active->lookup,!!active->take,!!active->clone);
}

static W now(void) {
    struct timespec t;
    REQUIRE(!clock_gettime(CLOCK_MONOTONIC_RAW,&t));
    return (W)t.tv_sec*1000000000+t.tv_nsec;
}
