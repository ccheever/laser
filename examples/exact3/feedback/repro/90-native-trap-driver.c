#include "90-native-trap-row.h"
#include <stdio.h>
int main(void){ uint32_t out=77; LaserSliceU8 s={(const uint8_t*)"abcdefghi",9};
 uint32_t st=laser_count(s,5,4294967295u,&out); printf("status %u out %u\n",st,out);
 st=laser_count(s,5,4,&out); printf("status %u out %u\n",st,out); return 0;}
