#include "generator.h"
#include <stdio.h>
static uint8_t table[16384],out[65536];
int main(void) {
  size_t n = fread(table, 1, sizeof table, stdin);
  if (!feof(stdin)) return 1;
  for (int js=0; js<=1; js++) {
    uint32_t count;
    if (laser_wire_generate((LaserSliceU8){table,n}, js,
         (LaserMutSliceU8){out,sizeof out}, &count) || !count) return 2;
    FILE *f=fopen(js?"wire.mjs":"schema.lsrk","wb");
    if (!f || fwrite(out,1,count,f)!=count || fclose(f)) return 3;
  }
}
