// Include only in the generated modules. Count the runtime's allocator
// calls while forwarding each request unchanged.
#include <stdlib.h>
void *frames_alloc(size_t bytes);
void *frames_resize(void *ptr, size_t bytes);
#define malloc frames_alloc
#define realloc frames_resize
