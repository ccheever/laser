/* Native differential tests. Deliberately ordinary C reference loops. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;

u64 window(const u8 *,u32,const u8 *,u32,u32);
u64 carry(const u64 *,u32,const u64 *,u32,u64 *,u32,u64 *,u32);
u64 scatter(const u16 *,u32,const u32 *,u32,u8 *,u32,u64);
u64 partial(u64 *,u32,u32);
u64 count(const u32 *,u32,u32);
u64 stacked(u64,u64,u64,u64,u64,u64,u64,u64,u32,u32,u64,const u16 *,u32);
u64 arithmetic(u64,u64);
u64 linear(u64,u64,u64);
u64 lanes(u64 *,u32,const u64 *,u32);
u64 narrow(u16 *,u32,u32 *,u32);
u64 first(const u8 *,u32,u64);

static u64 next(u64 *s) {
    *s ^= *s<<13;
    *s ^= *s>>7;
    *s ^= *s<<17;
    return *s;
}

static void windows(u64 *s) {
    u8 data[128],needle[128];
    for (u32 i=0;i<128;i++) data[i]=needle[i]=i%7;
    for (u32 n=0;n<=65;n++) for (u32 m=0;m<=65;m++) for (u32 p=0;p<=66;p++) {
        const u8 *q = data + (next(s)%60);
        u64 want = p>n || m>n-p ? 2 : (u64)(memcmp(data+p,q,m)==0);
        assert(window(data,n,q,m,p)==want);
    }
    assert(window(data,128,data,128,UINT32_MAX)==2);
    assert(window(data,0,data,0,0)==1);
    for (u32 n=1;n<=128;n++) {
        assert(window(data,128,needle,n,0)==1);
        u32 j=next(s)%n;
        needle[j]^=128;
        assert(window(data,128,needle,n,0)==0);
        needle[j]^=128;
    }
}

static void carries(u64 *s) {
    enum { N=130 };
    u64 defs[N],uses[N],incoming[N],after[N],want_i[N],want_a[N];
    for (int k=0;k<6000;k++) {
        for (int i=0;i<N;i++) {
            defs[i]=next(s);
            uses[i]=next(s);
            incoming[i]=want_i[i]=next(s);
            after[i]=want_a[i]=next(s);
        }
        u32 n=k%129,m=n,j=n,h=n;
        if (k%17==3) m++;
        if (k%17==4) j++;
        if (k%17==5) h++;
        const u64 *d=defs+1,*u=k%2 ? uses+1 : defs;
        u64 ok=(m==n && n==j && n==h && n%4==0);
        if (ok) {
            u64 state[4]={0};
            for (int i=(int)n-1;i>=0;i--) {
                want_a[i+1]=state[i%4] & ~d[i];
                want_i[i+1]=state[i%4]=want_a[i+1] | u[i];
            }
        }
        assert(carry(d,n,u,m,incoming+1,j,after+1,h)==ok);
        assert(!memcmp(want_i,incoming,sizeof(incoming)));
        assert(!memcmp(want_a,after,sizeof(after)));
    }
}

static void extra(u64 *s) {
    u64 x[6]={1,2,3,4,5,6},y[6]={6,4,5,2,1,9};
    u16 data[6]={2,4,6,8,10,12};
    u32 ix[6]={0,0,1,2,8,3};
    u8 dst[4]={1,2,3,4};
    assert(scatter(data,6,ix,6,dst,4,1)==42);
    assert(dst[0]==9 && dst[1]==9 && dst[2]==12 && dst[3]==4);
    assert(scatter(data,6,ix,5,dst,4,1)==42 && dst[0]==9);
    assert(scatter(data,6,ix,6,dst,4,245)==1 && dst[0]==0);
    assert(partial(x,6,UINT32_MAX)==8);
    assert(partial(x,6,5)==8 && x[5]==7);
    assert(partial(x,6,3)==5 && x[4]==5);
    assert(first(dst,4,UINT64_MAX)==17);
    dst[0]=8;
    assert(first(dst,4,UINT64_MAX)==4);
    assert(stacked(1,2,3,4,5,6,7,8,UINT32_MAX,2,0x80000000000ULL,data,6)
            == ((36+UINT64_C(4294967295)+2+0x80000000000ULL)^2));
    for (u32 k=0;k<2000;k++) {
        u64 a=next(s),b=k<65 ? k : next(s);
        u64 c=((~a << (b&63)) ^ (a >> (b&63))) + (b ? a%b : a);
        assert(linear(a,b,c)==((a*b+c)^(c-a*b)));
        u64 rot=(c>>(b&63)) | (c<<((-b)&63));
        assert(arithmetic(a,b)==(rot^(b ? a/b : 0)^0xdeadbeef88ff9000ULL));
        for (int t=0;t<6;t++) {
            x[t]=next(s);
            y[t]=next(s);
            ix[t]=next(s)%14;
        }
        u32 start=k%8;
        u64 score=0,want[6];
        for (int i=5;i>=(int)start;i--) {
            if (i==3) continue;
            if (!(ix[i]&1) && (ix[i]>5 || !i)) score+=ix[i];
            else for (u32 j=0;j<3;j++) {
                if (i+j==4) break;
                score=score*3+j;
            }
        }
        assert(count(ix,6,start)==score);
        for (int i=0;i<6;i++) want[i]=((x[i]&y[i])+~y[i]) ^ (x[i]-y[i]);
        assert(lanes(x,6,y,6)==1 && !memcmp(want,x,sizeof(x)));
        u16 v=a;
        u32 w=b;
        u64 prod=(u64)v*w;
        assert(narrow(&v,1,&w,1)==(u64)(u16)prod+(u32)(prod-9));
        assert(v==(u16)prod && w==(u32)(prod-9));
    }
}

int main(void) {
    u64 seed=0x715deadb;
    windows(&seed);
    carries(&seed);
    extra(&seed);
    puts("native differential tests passed");
}
