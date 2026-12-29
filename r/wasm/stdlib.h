// rt.h names this for programs that print. A library for JavaScript prints nothing, and WebAssembly has no C library.
#include <stddef.h>
float strtof(const char *, char **);
double strtod(const char *, char **);
void *malloc(size_t), *realloc(void *, size_t), free(void *);
