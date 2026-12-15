// Confine the allocation fault to the generated module in this test binary.
#include <stdlib.h>
static int refusing;
void refuse_growth(int flag) { refusing = flag; }
#define malloc(bytes) (refusing ? NULL : malloc(bytes))
#define realloc(ptr, bytes) (refusing ? NULL : realloc(ptr, bytes))
#include "sizing.c"
