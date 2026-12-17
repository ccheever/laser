// External oracle. Keep the complete initialized arrays and compare both guards.
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef uint64_t W;
extern W paired(W *, uint32_t, W);

static W reference(W *data, uint32_t n, W k, int overlap) {
    if (k>n) return 2;
    if (overlap && k && k<n) return UINT64_MAX;
    W a=3,b=7;
    for (W i=0;i<k && i<n-k;i++) {
        W r=data[k+i];
        if (!r) return 0;
        a^=data[i];
        b+=r+a;
        data[i]=b;
        data[k+i]=a;
    }
    return 1;
}

int main(int argc, char **argv) {
    (void)argv;
    W count=0;
    for (unsigned n=0;n<=64;n++)
        for (unsigned index=0;index<=n+2;index++)
            for (int mode=0;mode<4;mode++) {
                W x[66], y[66], k=index==n+2 ? UINT64_MAX : index;
                for (unsigned i=0;i<66;i++)
                    x[i]=mode==1 ? UINT64_MAX : (i+count+1)*UINT64_C(0x9e3779b97f4a7c15);
                if (mode>=2 && k<n && k>0) {
                    W m=k<n-k ? k : n-k;
                    x[k+1+(mode==2 ? 0 : m-1)]=0;
                }
                memcpy(y,x,sizeof x);
                W want=reference(y+1,n,k,argc==2);
                W got=paired(x+1,n,k);
                if (want!=got || memcmp(x,y,sizeof x)) {
                    fprintf(stderr,"n=%u cut=%llu mode=%d\n",n,(unsigned long long)k,mode);
                    return 1;
                }
                count++;
            }
    printf("%llu cases\n",(unsigned long long)count);
    return count!=9100;
}
