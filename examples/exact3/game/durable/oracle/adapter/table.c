#include "gdur.h"
#include <stdio.h>
int main(void) {
    uint8_t text[128];
    puts("pub const TABLE: [(&str,&str);4] = [");
    for (uint32_t tag=1;tag<=4;tag++) {
        uint32_t n=0;
        if (laser_gdur_format(tag,0,(LaserMutSliceU8){text,128},true,&n) || n<7) return 1;
        printf("(\"%.5s\",\"%.*s\"),\n",text,(int)n-7,text+7);
    }
    puts("];");
}
