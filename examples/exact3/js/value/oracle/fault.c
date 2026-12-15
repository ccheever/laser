#include "fault.h"
#include <stdio.h>
#include <stdlib.h>

static LaserSliceU8 part(void) {
    unsigned char b[4];
    if (fread(b,1,4,stdin)!=4) exit(2);
    uint32_t n = b[0] | (b[1]<<8) | (b[2]<<16) | ((uint32_t)b[3]<<24);
    uint8_t *p = malloc(n ? n : 1);
    if (!p || fread(p,1,n,stdin)!=n) exit(2);
    return (LaserSliceU8){p,n};
}

int main(void) {
    bool ok = false;
#define CHECK(name) if (laser_##name(&ok) || !ok) { fprintf(stderr,"%s failed\n",#name); return 1; }
#include "tests.h"
    unsigned i = 0;
    for (int op; (op=getchar())!=EOF; ) {
        LaserSliceU8 a=part(), b=part(), w=part();
        uint32_t result = 0;
        ++i;
        if (op==7 ? (laser_jv_sequence(b,a.ptr[0]!=0,&result) || result)
                  : (laser_jv_vector(op,a,b,w,&ok) || !ok)) {
            fprintf(stderr,"record %u op %d failed\n",i,op);
            return 1;
        }
        free((void *)a.ptr);
        free((void *)b.ptr);
        free((void *)w.ptr);
    }
    return i && !ferror(stdin) ? 0 : 2;
}
