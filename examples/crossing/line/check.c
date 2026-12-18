// @ref LLP 0049.019#before-dispatch — retain logical widths outside the index.
// No physical representation assumed for committed cells.
#include "api.h"
static U seed=0x7818af4, line[MAX+16], old[MAX+16], input[4120], original[4120];
static W ends[MAX+1];
static U draw(void) { return seed=seed*1664525+1013904223; }

static U answer(U n,U x) {
    U below=0;
    for (U i=1;i<=n;i++) below+=ends[i]<=x;
    return below;
}
static void query(const Arm *a, Edit d,U n,U x) {
    U want=n>d.len||d.len>MAX ? UINT32_MAX:answer(n,x);
    U got=~want;
    assert(!a->hit((Read){d.ptr,d.len},n,x,&got));
    assert(got==want);
}

static U extend(const Arm *a,Edit d,U used,Read src,U width,int all) {
    U next=used;
    W want=UINT64_MAX;
    int invalid=d.len>MAX || used>d.len;
    if (!invalid) {
        for (U i=0;i<src.len && next<d.len;++i) {
            W sum=ends[next]+src.ptr[i];
            if (sum>width) break;
            ends[++next]=sum;
        }
        want=((W)next<<32)|ends[next];
    }
    size_t bytes=sizeof(U)*(d.len+12);
    memcpy(old,line,bytes);
    memcpy(original,input,sizeof(input));
    W got=~want;
    assert(!a->fit(src,d,used,width,&got));
    assert(got==want && !memcmp(original,input,sizeof(input)));
    size_t start=d.ptr ? (size_t)(d.ptr-line):0;
    for (U i=0;i<d.len+12;i++)
        if (invalid || i<start+used || i>=start+next) assert(line[i]==old[i]);
    memcpy(old,line,bytes);
    query(a,d,next,0);
    query(a,d,next,UINT32_MAX);
    if (!invalid) {
        query(a,d,next,draw());
        query(a,d,next,(U)ends[next]);
        for (U i=0;all && i<=next;i++) {
            U x=(U)ends[i];
            query(a,d,next,x);
            query(a,d,next,x-1);
            query(a,d,next,x+1);
        }
    }
    assert(!memcmp(old,line,bytes));
    return next;
}

void check(void) {
    for (U j=0;j<4;j++) {
        const Arm *a=&arms[j];
        seed=0x7818af4;
        for (U i=0;i<MAX+16;++i) line[i]=draw();
        extend(a,(Edit){NULL,0},0,(Read){NULL,0},0,1);
        extend(a,(Edit){NULL,0},UINT32_MAX,(Read){NULL,0},UINT32_MAX,0);
        extend(a,(Edit){line,MAX+1},0,(Read){input,7},9,0);
        extend(a,(Edit){line,MAX},0,(Read){input,7},0,1);
        for (U t=0;t<400;t++) {
            U capacity=t%68;
            Edit d={line+1+t%4,capacity};
            extend(a,d,capacity+1,(Read){NULL,0},18,0);
            U n=0;
            for (U r=0;r<12;r++) {
                U length=draw()%48, *p=input+1+(t/4)%4;
                U limit=r%4 ? UINT32_MAX:draw()%80;
                if (n && r%3==0) n=draw()%(n+1);
                for (U i=0;i<length;i++)
                    p[i]=(r%5==0)?0:((i==1 && r%3==1)?UINT32_MAX:draw()%7);
                n=extend(a,d,n,(Read){length?p:NULL,length},limit,1);
            }
        }
        for (U n=17;n<=4096;n=n==17?257:4096) {
            for (U i=0;i<n;i++) input[i]=(i*17)%31;
            Edit d={line+1,n};
            U v=extend(a,d,0,(Read){input,n},UINT32_MAX,1);
            assert(v==n);
            extend(a,d,v,(Read){input,n},0,0);
            if (n==4096) break;
        }
        printf("%s ok\n",a->name);
    }
}
