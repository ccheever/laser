// @ref LLP 0049.009#comparison — reuse the first trial's independent logical model and allocation oracle.
#include "driver.c"
typedef W Handoff(W *, W *, W *, N);
typedef W Merge(W *, W *);
typedef W Transfer(W *, W *, N);
typedef W Revise(W *, N, W);
typedef struct {
    Merge *merge, *fast;
    Transfer *transfer;
    Revise *revise;
    Handoff *handoff;
} Changes;
#include "changes.h"

static const Changes *ops;
static unsigned cases;
typedef struct { W state[4], words[3*MAX]; } Snapshot;
static Snapshot before[2];

static void record(Model *r, Snapshot *s, int compare) {
    W *p=s->words;
    for (int j=-1;j<2;j++) {
        if (j!=-1 && !r->n) continue;
        W *addr=j==-1 ? r->state : (W *)(uintptr_t)r->address[j];
        W *dest=j==-1 ? s->state : p;
        size_t size=j==-1 ? 4 : j==0 ? 2*r->n : r->n;
        if (compare) REQUIRE(!memcmp(dest,addr,size*sizeof(W)));
        else memcpy(dest,addr,size*sizeof(W));
        if (j==0) p+=size;
    }
}

static void snapshot(int compare) {
    record(&a,&before[0],compare);
    record(&b,&before[1],compare);
}

static void transfer(N cancel) {
    start_call();
    W want=(a.n || !b.n) ? 2 : cancel ? 3 : 1;
    snapshot(0);
    REQUIRE(ops->transfer(a.state,b.state,cancel)==want);
    if (want==1) {
        copy_model(&a,&b);
        memcpy(a.address,b.address,sizeof(b.address));
        forget(&b);
    } else snapshot(1);
    observe(&a,&b);
}

static void revise(Model *r,N id,W increment) {
    start_call();
    W want=0;
    if (id<r->n && r->position[id]) {
        N i=r->position[id]-1;
        W old_value=r->total[i];
        r->total[i]+=increment;
        want=old_value^r->total[i];
    }
    REQUIRE(ops->revise(r->state,id,increment)==want);
    observe(&a,&b);
}

static void merge(int fast) {
    start_call();
    W want=(!a.n || !b.n) ? 2 : 1;
    if (want==1) for (N i=0;i<b.used;i++) if (b.key[i]>=a.n) want=0;
    snapshot(0);
    Merge *fn=fast ? ops->fast : ops->merge;
    if (fast==2) {
        W scratch[4]={0}, empty[4]={0};
        REQUIRE(ops->handoff(a.state,scratch,b.state,0)==want);
        REQUIRE(!memcmp(scratch,empty,sizeof(empty)));
    } else REQUIRE(fn(a.state,b.state)==want);
    REQUIRE(host.attempts==0 && host.releases==(want==1 ? 2 : 0));
    if (want!=1) {
        snapshot(1);
        observe(&a,&b);
    } else {
        expect_release(&b,0);
        for (N i=0;i<b.used;i++) {
            N id=b.key[i];
            if (!a.position[id]) {
                a.key[a.used]=id;
                a.total[a.used]=a.count[a.used]=0;
                a.position[id]=1+ a.used++;
            }
            a.total[a.position[id]-1]+=b.total[i];
            a.count[a.position[id]-1]+=b.count[i];
        }
        forget(&b);
        check_state(&a);
        check_state(&b);
        REQUIRE(host.bytes==24ULL*a.n);
        digest(&a);
        readback(&a,BATCH,0,0);
    }
    cases++;
}

static void populate(Model *r,N m,N range,N bad,int fast) {
    REQUIRE(m<=BATCH && range && range<=r->n);
    for (N i=0;i<m;i++) {
        key[i]=original[i]=(i==bad ? range : (N)(random_word()%range));
        amount[i]=old[i]=(i%3==0 ? UINT64_MAX : i%3==1 ? 0 : random_word());
    }
    feed(r,m,m,fast);
}

static void validate(int pos) {
    active=&arms[pos];
    ops=&changes[pos];
    host=(Hooks){0};
    step=cases=0;
    for (int fast=0;fast<3;fast++) {
        seed=0x615698;
        merge(fast);
        transfer(1);
        revise(&b,3,8);
        for (N i=0;i<100;i++) {
            N n=i==99 ? MAX : i<8 ? i+1 : 5+(N)(random_word()%386);
            N m=i==99 ? MAX : i%4==0 ? 1 : i%4==1 ? n : n+15;
            N common=n<m ? n : m;
            init(&b,m,0);
            merge(fast);
            transfer(0xffffffff);
            init(&a,n,0);
            transfer(0);
            populate(&a,i%3 ? 2*n>BATCH ? BATCH : 2*n : 0,n,UINT32_MAX,0);
            N len=i==99 ? BATCH : i%10==0 ? 0 : i*7+3;
            N bad=m>n && len && i%5 ? (i%3==0 ? 0 : i%3==1 ? len/2 : len-1) : UINT32_MAX;
            populate(&b,len,common,bad,fast);
            revise(&b,UINT32_MAX,2);
            revise(&a,n,UINT64_MAX);
            revise(&b,0,1);
            if (b.used) {
                revise(&b,b.key[b.used-1],UINT64_MAX);
                revise(&b,b.key[0],random_word());
            }
            if (fast==2) {
                W scratch[4]={0}, empty[4]={0};
                snapshot(0);
                start_call();
                REQUIRE(ops->handoff(a.state,scratch,b.state,7)==3);
                REQUIRE(!memcmp(scratch,empty,sizeof(empty)));
                snapshot(1);
                observe(&a,&b);
                REQUIRE(ops->handoff(a.state,b.state,scratch,0)==2);
                REQUIRE(!memcmp(scratch,empty,sizeof(empty)));
                snapshot(1);
                observe(&a,&b);
            }
            merge(fast);
            if (b.n) {
                digest(&b);
                merge(!fast);
                drop(&b);
            }
            merge(fast);
            give(&b,&a);
            transfer(1);
            transfer(0);
            populate(&a,13,n,UINT32_MAX,fast);
            init(&b,n,0);
            populate(&b,25,n,UINT32_MAX,!fast);
            merge(!fast);
            drop(&a);
            drop(&b);
        }
    }
    REQUIRE(!host.bytes);
    fprintf(stderr,"%s changes steps=%u merges=%u peak=%llu\n",active->name,step,cases,
            (unsigned long long)host.peak);
}

// @ref LLP 0049.009.000#falsification-and-disposition — buffers stay hot.
// A transfer pair uses both directions. Every success times source cleanup.
static W sample(int pos, int job, W *checksum) {
    active=&arms[pos];
    ops=&changes[pos];
    host=(Hooks){0};
    W left[4]={0}, tmp[4]={0}, right[4]={0};
    W elapsed=0, sum=0;
    N n=1024, len=767;
    for (N i=0;i<len;i++) {
        key[i]=i;
        amount[i]=~(W)i;
    }
    if (job==0) {
        REQUIRE(active->init(left,n)==1);
        W start=now();
        for (N i=0;i<32768;i++) {
            sum+=ops->transfer(right,left,0);
            sum+=ops->transfer(left,right,0);
        }
        elapsed=now()-start;
        REQUIRE(sum==65536 && active->drop(left)==1);
    } else {
        if (job==1) key[len-1]=n;
        for (N rep=0;rep<96;rep++) {
            REQUIRE(active->init(left,n)==1);
            REQUIRE(active->init(right,job==2 ? n : n+33)==1);
            REQUIRE(active->feed(left,key+256,256,amount,256)==256);
            REQUIRE(active->feed(right,key,len,amount,len)==len);
            W start=now();
            W r=ops->handoff(left,tmp,right,0);
            elapsed+=now()-start;
            REQUIRE(r==(W)(job!=1));
            sum+=active->digest(left,123)+r;
            if (job==1) REQUIRE(active->drop(right)==1);
            REQUIRE(active->drop(left)==1);
        }
    }
    REQUIRE(!host.bytes);
    *checksum=sum;
    return elapsed;
}

int main(int argc,char **argv) {
    if (argc==1) {
        for (int pos=0;pos<ENTRIES;pos++) {
            verify(&arms[pos]);
            validate(pos);
        }
        return 0;
    }
    int seq=atoi(argv[1]);
    const char *jobs[]={"transfer","late","equal","larger"};
    for (int task=0;task<4;task++) {
        int job=(seq+task)%4;
        W totals[ENTRIES]={0},expected=0;
        for (int round=0;round<=ENTRIES;round++) for (int i=0;i<ENTRIES;i++) {
            int pos=(seq+round+(seq%2 ? ENTRIES-1-i : i))%ENTRIES;
            W sum=0;
            W elapsed=sample(pos,job,&sum);
            if (!round && !i) expected=sum;
            REQUIRE(sum==expected);
            if (round) totals[pos]+=elapsed;
        }
        for (int i=0;i<ENTRIES;i++)
            printf("%s,%s,%d,%"PRIu64"\n",jobs[job],arms[i].name,
                   ENTRIES*(job ? 96 : 65536),totals[i]);
    }
    return 0;
}
