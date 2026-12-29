#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
void line(const uint8_t *text, uint32_t n) { fwrite(text, 1, n, stdout); putchar('\n'); fflush(stdout); }
uint32_t t1(uint32_t n) { return n; }                       // the compiler makes up such names as well
uint32_t now(void) { return 7; }                            // and the runner has one of its own
uint32_t tries(void) { return getenv("TRIES") ? atoi(getenv("TRIES")) : 2; }
