// @ref LLP 0049.000#measurements-chosen-before-timing — use the same flat ABI throughout.
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

typedef uint64_t W;
typedef uint32_t N;
typedef W Carry(const W *,N,const W *,N,W *,N,W *,N);
typedef W Unfold(W *,N);
typedef W Compose(const W *,N,W *,N,W *,N);
typedef W Solve(const N *,N,const N *,N,const W *,N,const W *,N,W *,N,W *,N,W);
typedef W Accumulate(const N *,N,const W *,N,W *,N);
// The entrants have only a 64-bit scalar type. Widen the same 32-bit
// cut explicitly at the host boundary for both calls and the K adapter.
typedef W Split(W *, N, W);
typedef struct {
    const char *name;
    Carry *carry;
    Unfold *unfold;
    Compose *compose;
    Solve *solve;
    Accumulate *accumulate;
    Split *split;
    Split *partition;
} Entry;

// Generated declarations include only symbols present in the linked inputs.
#include "entries.h"

enum { CARRY, UNFOLD, COMPOSE, SOLVE, ACCUMULATE, SPLIT, PARTITION, TASKS };
static const char *const names[] = {"carry", "unfold", "compose", "solve", "accumulate", "split", "partition"};
static const char *const types[] = {"8888", "8", "888", "448888", "488", "8", "8"};
enum { ARMS = sizeof(entries)/sizeof(Entry), MAX_COUNT = 1025 };

typedef union {
    W wide[MAX_COUNT+4];
    N narrow[2*(MAX_COUNT+4)];
} Buffer;

typedef struct {
    N job, ordinal;
    W limit, answer;
    N len[6];
    Buffer input[6], want[6];
} Case;

static void read_bytes(FILE *f, void *out, size_t bytes) {
    if (fread(out,1,bytes,f)!=bytes) abort();
}

static int read_case(FILE *f, Case *c) {
    if (fread(&c->job,sizeof(N),1,f)!=1) return 0;
    if (c->job >= TASKS) abort();
    read_bytes(f,&c->ordinal,sizeof(N));
    read_bytes(f,&c->limit,sizeof(W));
    read_bytes(f,&c->answer,sizeof(W));
    for (int b=0; types[c->job][b]; ++b) {
        read_bytes(f,&c->len[b],sizeof(N));
        if (c->len[b]>MAX_COUNT) abort();
        memset(&c->input[b],0xad+b,sizeof(Buffer));
        c->want[b]=c->input[b];
        size_t bytes = (types[c->job][b]-'0')*c->len[b];
        // Leave a guard word before the data and exercise 8-byte alignment.
        read_bytes(f,c->input[b].wide+1,bytes);
        read_bytes(f,c->want[b].wide+1,bytes);
    }
    return 1;
}

static int supports(const Entry *p, N job) {
    switch (job) {
        case CARRY: return p->carry!=NULL;
        case UNFOLD: return p->unfold!=NULL;
        case COMPOSE: return p->compose!=NULL;
        case SOLVE: return p->solve!=NULL;
        case ACCUMULATE: return p->accumulate!=NULL;
        case SPLIT: return p->split!=NULL;
        case PARTITION: return p->partition!=NULL;
    }
    abort();
}

static W invoke(const Entry *p, const Case *c, Buffer *buf) {
    const N *n=c->len;
    switch (c->job) {
        case CARRY: return p->carry(buf[0].wide+1,n[0],buf[1].wide+1,n[1],
                                    buf[2].wide+1,n[2],buf[3].wide+1,n[3]);
        case UNFOLD: return p->unfold(buf[0].wide+1,n[0]);
        case COMPOSE: return p->compose(buf[0].wide+1,n[0],buf[1].wide+1,n[1],
                                        buf[2].wide+1,n[2]);
        case SOLVE: return p->solve(buf[0].narrow+2,n[0],buf[1].narrow+2,n[1],
                                    buf[2].wide+1,n[2],buf[3].wide+1,n[3],
                                    buf[4].wide+1,n[4],buf[5].wide+1,n[5],c->limit);
        case ACCUMULATE: return p->accumulate(buf[0].narrow+2,n[0],buf[1].wide+1,n[1],
                                              buf[2].wide+1,n[2]);
        case SPLIT: return p->split(buf[0].wide+1,n[0],(N)c->limit);
        case PARTITION: return p->partition(buf[0].wide+1,n[0],(N)c->limit);
    }
    abort();
}

static void check(const Case *c, const Entry *arm) {
    Buffer buf[6];
    memcpy(buf,c->input,sizeof(buf));
    W answer=invoke(arm,c,buf);
    int mismatch=-1;
    for (int i=0; types[c->job][i]; ++i) {
        if (memcmp(&buf[i],&c->want[i],sizeof(Buffer))!=0) {
            mismatch=i;
            break;
        }
    }
    if (answer!=c->answer || mismatch>=0) {
        fprintf(stderr,"%s %s case %u got %"PRIu64" expected %"PRIu64" first differing buffer %d\n",
                arm->name,names[c->job],c->ordinal,answer,c->answer,mismatch);
        exit(1);
    }
}

static void verify(FILE *f) {
    Case c={0};
    N counts[TASKS]={0};
    while (read_case(f,&c)) {
        if (++counts[c.job]!=c.ordinal) abort();
        for (int a=0;a<ARMS;++a)
            if (supports(&entries[a],c.job)) check(&c,&entries[a]);
    }
    for (int a=0;a<ARMS;++a) {
        fprintf(stderr,"%s",entries[a].name);
        for (int j=0;j<TASKS;++j) if (supports(&entries[a],j))
            fprintf(stderr," %s=%u",names[j],counts[j]);
        fputc('\n',stderr);
    }
}

static W ns(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC_RAW,&t)) abort();
    return (W)t.tv_sec*1000000000u+t.tv_nsec;
}

static void time_case(const Case *c, int seed) {
    const Entry *arms[ARMS];
    W elapsed[ARMS]={0};
    Buffer buf[6];
    int count=0;
    for (int a=0;a<ARMS;++a)
        if (supports(&entries[a],c->job)) arms[count++]=&entries[a];
    const int reps = c->job==SOLVE ? 24 : 1024;
    for (int round=0;round<=count;++round) {
        for (int slot=0;slot<count;++slot) {
            int pos=(seed+round+(seed%2 ? count-1-slot : slot))%count;
            const Entry *arm=arms[pos];
            memcpy(buf,c->input,sizeof(buf));
            W sum=0;
            W start=ns();
            for (int i=0;i<reps;++i) {
                if (c->job==SOLVE) {
                    memset(buf[4].wide+1,0,8*c->len[4]);
                    memset(buf[5].wide+1,0,8*c->len[5]);
                }
                sum+=invoke(arm,c,buf);
            }
            W duration=ns()-start;
            if (round>0) elapsed[pos]+=duration;
            if (sum!=c->answer*reps) abort();
            for (int i=0;types[c->job][i];++i)
                if (memcmp(&buf[i],&c->want[i],sizeof(Buffer))) abort();
        }
    }
    for (int i=0;i<count;++i)
        printf("%s,%s,%d,%"PRIu64"\n",names[c->job],arms[i]->name,count*reps,elapsed[i]);
}

int main(int argc,char **argv) {
    if (argc!=2 && argc!=3) return 2;
    FILE *f = fopen(argv[1],"rb");
    if (!f) return 2;
    if (argc==2) verify(f);
    else {
        Case c={0};
        for (int j=0;j<3;++j) {
            if (!read_case(f,&c)) abort();
            time_case(&c,atoi(argv[2]));
        }
    }
    fclose(f);
    return 0;
}
