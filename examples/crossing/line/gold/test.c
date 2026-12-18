#include <assert.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <sys/mman.h>
#include <unistd.h>
#include <pthread.h>

typedef struct {const uint32_t *ptr; uint32_t len;} Read;
typedef struct {uint32_t *ptr; uint32_t len;} Edit;
uint32_t gold_fit(Read, Edit, uint32_t, uint32_t, uint64_t *);
uint32_t gold_hit(Read, uint32_t, uint32_t, uint32_t *);
#define R(p,n) ((Read){(p),(n)})
#define E(p,n) ((Edit){(p),(n)})
#define MAXC (1u<<20)
static uint32_t state=172853;
static uint32_t rng(void){
    uint32_t x=state;
    x^=x<<13;x^=x>>17;x^=x<<5;
    return state=x;
}
static uint32_t a[MAXC+2], b[MAXC+2], copy[MAXC+2], want[MAXC+2];
static void invalid(void) {
    uint64_t r; uint32_t h;
    for(int i=0; i<4; i++) {
        uint32_t c=(uint32_t[]){0, 12, MAXC, MAXC+1}[i], u=i==3?0:c+1;
        b[0]=1;b[c-!!c]=2;
        assert(gold_fit(R(a,5),E(b,c),u,123,&r)==0 && r==UINT64_MAX);
        assert(gold_hit(R(b,c),u,7,&h)==0 && h==UINT32_MAX);
        assert(b[c-!!c]==2 && (!c || b[0]==1));
    }
    assert(!gold_fit(R(NULL,0),E(NULL,0),0,1,&r) && !r);
    assert(!gold_hit(R(NULL,0),0,1,&h) && !h);
}
static void query(uint32_t *line, unsigned c, unsigned u, unsigned x) {
    uint32_t h=UINT32_MAX-1, e=0;
    while(e<u && want[e]<=x) ++e;
    assert(!gold_hit(R(line,c),u,x,&h));
    if(h!=e){
        fprintf(stderr,"hit mismatch c=%u u=%u x=%u expected=%u got=%u\n",c,u,x,e,h);
        abort();
    }
}
static uint32_t check(uint32_t *in, uint32_t n, uint32_t *line, uint32_t c, uint32_t u, uint32_t lim){
    uint64_t r=175, v=u?want[u-1]:0;
    uint32_t k=u;
    while(k<c && k-u<n && v+in[k-u]<=lim){v+=in[k-u];want[k++]=v;}
    assert(!gold_fit(R(in,n),E(line,c),u,lim,&r));
    if((r>>32)!=k || (uint32_t)r!=v || memcmp(want,line,c*4)){
        fprintf(stderr,"fit mismatch n=%u c=%u u=%u lim=%u expected=%u/%llu got=%llu/%u\n",n,c,u,lim,k,v,r>>32,(uint32_t)r);
        abort();
    }
    return k;
}
static void exercise(void){
    invalid();
    for(unsigned iter=0;iter<4000;iter++){
        uint32_t c= iter<512?iter:rng()%1500;
        for(unsigned i=0;i<c+2;i++) want[i]=b[i]=rng();
        uint32_t u=0;
        for(int j=0;j<10;j++){
            unsigned n=rng()%(c+83);
            uint32_t running=u?want[u-1]:0, lim=running;
            unsigned f=rng()%(n+1);
            for(unsigned i=0;i<n;i++){
                a[i]=copy[i]=rng()%4==0?0:rng()%72;
                if(i==f && j%3==1)a[i]=copy[i]=UINT32_MAX-(rng()%11);
                if(i<f)lim+=a[i];
            }
            switch(j%5){
                case 0:lim=UINT32_MAX;break;
                case 2:lim=running?running-1:0;break;
                case 3:lim=running;break;
            }
            u=check(a,n,b,c,u,lim);
            assert(!memcmp(a,copy,n*4));
            query(b,c,u,0);
            query(b,c,u,UINT32_MAX);
            for(int h=0;h<5;h++){
                unsigned k=rng()%(u+1), x=k?want[rng()%k]:0;
                query(b,c,k,x); query(b,c,k,x-1);
            }
            assert(!memcmp(want,b,(c+2)*4));
            u=rng()%(u+1);
        }
    }
    for(unsigned i=0;i<MAXC;i++)a[i]=i%11==0?0:1;
    assert(check(a,MAXC,b,MAXC,0,UINT32_MAX)==MAXC);
    for(int i=0;i<30;i++)query(b,MAXC,MAXC,rng()%MAXC);
    for(int j=0; j<=20; j++){
        unsigned k=1u<<j;
        for(int d=-1;d<=1;d++){
            unsigned u=k+d;
            if(u>MAXC)continue;
            query(b,u,u,0); query(b,u,u,UINT32_MAX);
            if(u)query(b,u,u,want[u-1]-1);
            if(u)query(b,u,u,want[u/2]);
        }
    }
    for(unsigned i=0;i<96;i++){
        for(unsigned j=0;j<96;j++) a[j]=0, b[j]=want[j]=rng();
        a[i]=UINT32_MAX;
        assert(check(a,96,b,96,0,UINT32_MAX)==96);
        query(b,96,96,UINT32_MAX-1);query(b,96,96,UINT32_MAX);
        a[0]=1;
        assert(check(a,96,b,96,i+1,UINT32_MAX)==i+1);
        assert(check(a,96,b,96,i+1,UINT32_MAX-1)==i+1);
        if(i)assert(check(a,96,b,96,0,UINT32_MAX)==i);
        for(unsigned j=0;j<96;j++)a[j]=j<i ? 1 : UINT32_MAX;
        assert(check(a,96,b,96,0,UINT32_MAX-1)==i);
    }
    for(unsigned i=0;i<4096;i++) want[i]=b[i]=i/7;
    for(unsigned u=0;u<=512;u++){
        for(unsigned x=0;x<=u/7+1;x++)query(b,u,u,x);
    }
    for(unsigned u=513;u<=4096;u++){
        query(b,u,u,rng()%(u/7+1));query(b,u,u,want[u-1]-1);
    }
    unsigned pagesize=getpagesize();
    char *p=mmap(NULL,pagesize*4,PROT_READ|PROT_WRITE,MAP_PRIVATE|MAP_ANON,-1,0);
    assert(p!=MAP_FAILED);
    assert(!mprotect(p+pagesize,pagesize,PROT_NONE));
    assert(!mprotect(p+pagesize*3,pagesize,PROT_NONE));
    for(unsigned c=0;c<=129;c++)for(unsigned i=0;i<=c;i++){
        uint32_t *in=(uint32_t *)(p+pagesize)-c, *line=(uint32_t *)(p+pagesize*3)-c;
        for(unsigned j=0;j<c;j++) in[j]=1, want[j]=line[j]=rng();
        if(i<c)in[i]=UINT32_MAX;
        check(in,c,line,c,0,UINT32_MAX-1);
        query(line,c,i,0);
        query(line,c,i,UINT32_MAX);
        if(i<c) in[i]=0;
        check(in,c,line,c,0,UINT32_MAX);
        query(line,c,c,c/2);
    }
    // Start immediately after a guard, and protect the query line.
    uint32_t *edge=(uint32_t *)(p+2*pagesize);
    for(unsigned i=0;i<512;i++)edge[i]=want[i]=i/11;
    assert(!mprotect(edge,pagesize,PROT_READ));
    for(unsigned n=0;n<=512;n++){
        query(edge,n,n,0);query(edge,n,n,n/23);query(edge,n,n,UINT32_MAX);
    }
    // The input and old prefix sit on read-only pages. The final
    // page is writable for the extension only.
    assert(!mprotect(p+pagesize*3,pagesize,PROT_READ|PROT_WRITE));
    uint32_t *source=(uint32_t *)p;
    for(unsigned i=0;i<96;i++)source[i]=1;
    assert(!mprotect(p,pagesize,PROT_READ));
    unsigned count=pagesize/4;
    // Old prefix was initialized only through word 511; prepare it
    // completely before the protected call.
    assert(!mprotect(edge,pagesize,PROT_READ|PROT_WRITE));
    for(unsigned i=0;i<count+96;i++)edge[i]=want[i]=i;
    assert(!mprotect(edge,pagesize,PROT_READ));
    assert(check(source,96,edge,count+96,count,UINT32_MAX)==count+96);
    assert(!mprotect(edge+count,pagesize,PROT_READ));
    assert(check(source,96,edge,count+96,count,0)==count);
    munmap(p,pagesize*4);
    puts("checks passed");
}
#define CASES 256
typedef struct {
    uint32_t *src, *dst;
    uint32_t n, split, lim1, lim2, u, xs[8];
} Case;
static Case cs[CASES];
static uint32_t buf[CASES][4108];
static uint64_t clockns(void){return clock_gettime_nsec_np(CLOCK_UPTIME_RAW);}
static uint64_t sink;
static void setup(unsigned n,int mode){
    for(int i=0;i<CASES;i++){
        Case *s=cs+i;
        s->n=n;
        s->split=n/3+i%2;
        s->src=buf[i]+(i%4);
        s->dst=b+8+(i/4%4);
        s->u=mode==0?n:mode==1?n-n/10-1:s->split+i%4;
        unsigned sum=0;
        for(unsigned j=0;j<n;j++){
            s->src[j]=(rng()%5==0?0:1+rng()%1024);
            if(j==s->u)s->src[j]=15;
            sum+=s->src[j];
            copy[j]=sum;
        }
        s->lim1=copy[s->split-1]+rng()%30;
        s->lim2=copy[s->u-1]+rng()%8;
        for(int j=0;j<8;j++){
            unsigned end=j?s->u:s->split;
            s->xs[j]=(rng()%2?copy[rng()%end]:rng()%(copy[end-1]+12));
        }
    }
}
static void run(unsigned times,int type){
    uint64_t sum=0;
    for(unsigned i=0;i<times;i++){
        Case *s=cs+(i%CASES);
        uint64_t v;
        uint32_t h;
        Read rd=R(s->dst,s->n);
        Edit ed=E(s->dst,s->n);
        if(type!=2){
            gold_fit(R(s->src,s->split),ed,0,s->lim1,&v);
            if(type==0){
                gold_hit(rd,v>>32,s->xs[0],&h);
                sum+=h;
            }
            gold_fit(R(s->src+s->split,s->n-s->split),ed,v>>32,s->lim2,&v);
            sum+=v;
            if(type==0)for(int t=1;t<8;t++){
                gold_hit(rd,v>>32,s->xs[t],&h);sum+=h;
            }
        }else{
            for(int t=0;t<8;t++){
                gold_hit(R(a,s->n),s->u,s->xs[t],&h);sum+=h;
            }
        }
    }
    sink+=sum;
}
static void bench(int which){
    state=172853;
    puts("Median ns per operation group");
    puts("n mode  integrated_ns fit_pair_ns hit_8_ns");
    for(unsigned k=0;k<3;k++)for(int mode=0;mode<3;mode++){
        unsigned n=(unsigned[]){17,257,4096}[k];
        setup(n,mode);
        for(unsigned i=0;i<CASES;i++){
            Case *s=cs+i;
            memcpy(want,s->dst,n*sizeof(*want));
            assert(check(s->src,s->split,s->dst,n,0,s->lim1)==s->split);
            query(s->dst,n,s->split,s->xs[0]);
            assert(check(s->src+s->split,n-s->split,s->dst,n,s->split,s->lim2)==s->u);
            for(int j=1;j<8;j++)query(s->dst,n,s->u,s->xs[j]);
        }
        for(unsigned i=0;i<n;i++)a[i]=i*408;
        printf("%4u %d",n,mode);
        for(int type=0;type<3;type++){
            if(which>=0 && type!=which)continue;
            unsigned reps=(type==2?32768:k==2?8192:32768);
            run(CASES*4,type);
            double samples[15];
            fprintf(stderr,"%u %d %d %u",n,mode,type,reps);
            for(int t=0;t<15;t++){
                uint64_t start=clockns();
                run(reps,type);
                uint64_t elapsed=clockns()-start;
                fprintf(stderr," %llu",elapsed);
                double z=(double)elapsed/reps;
                int j=t;
                while(j>0 && samples[j-1]>z){samples[j]=samples[j-1];--j;}
                samples[j]=z;
            }
            fprintf(stderr,"\n");
            printf(" %8.2f",samples[7]);
        }
        puts("");fflush(stdout);
    }
    printf("sink=%llu\n",sink);
}
int main(int argc,char**argv){
    pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE,0);
    if(argc==1||!strcmp(argv[1],"check"))exercise();
    if(argc==1||strcmp(argv[1],"check"))bench(argc>1?atoi(argv[1]):-1);
}
