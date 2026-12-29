// rt.h names this for programs that print. A library for JavaScript prints nothing, and WebAssembly has no C library.
int printf(const char *, ...), snprintf(char *, __SIZE_TYPE__, const char *, ...), putchar(int);
