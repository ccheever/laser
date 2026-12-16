"""Exercise real u32 extents with a read-only anonymous mapping.
Request zero emits the fixed command without inspecting any input byte.
"""
import subprocess
PROGRAM=r'''
#include "sample.h"
#include <sys/mman.h>
#include <stdint.h>
int main(void) {
    const uint32_t limit=4294967200u;
    uint8_t *reserve=mmap(0,UINT32_MAX,PROT_READ,MAP_PRIVATE|MAP_ANON,-1,0);
    if (reserve==MAP_FAILED) return 8;
    uint8_t d[128]={0};
    const uint32_t lengths[]={limit-1,limit,limit+1,UINT32_MAX};
    for (int i=0;i<4;i++) {
        int64_t n=0;
        LaserSliceU8 input={reserve,lengths[i]};
        LaserMutSliceU8 output={d,sizeof d};
        if (laser_xcli_sign_action(0,input,output,&n)) return 9;
        if (i<2 ? n<=0 : n!=-2) return 10+i;
    }
    return munmap(reserve,UINT32_MAX)!=0;
}
'''

def extent(w):
    (w/'bounds.c').write_text(PROGRAM)
    subprocess.run(['cc','-Iabi','bounds.c','libsample.a','-o','extent'],cwd=w,check=True)
    subprocess.run([w/'extent'],cwd=w,check=True)
