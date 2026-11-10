/* Test-only stock-library adapter. No stock operation is used by the candidate. */
#include <stdint.h>
#include <stdlib.h>
#ifdef ZNG
#include "zlib-ng.h"
#define Stream zng_stream
#define INIT(s) zng_inflateInit(s)
#define INFLATE(s) zng_inflate(s,Z_SYNC_FLUSH)
#define END(s) zng_inflateEnd(s)
#define DICT(s,p,n) zng_inflateGetDictionary(s,p,n)
#define VALIDATE(s) zng_inflateValidate(s,0)
#else
#include <zlib.h>
#define Stream z_stream
#define INIT(s) inflateInit(s)
#define INFLATE(s) inflate(s,Z_SYNC_FLUSH)
#define END(s) inflateEnd(s)
#define DICT(s,p,n) inflateGetDictionary(s,p,n)
#define VALIDATE(s) inflateValidate(s,0)
#endif
void *oracle_new(void) {
    Stream *s = calloc(1,sizeof *s);
    if (!s || INIT(s) != Z_OK || VALIDATE(s) != Z_OK) abort();
    return s;
}
void oracle_free(void *p) { END((Stream *)p); free(p); }
int oracle_decode(void *p, const uint8_t *src, uint32_t n, uint8_t *out,
    uint32_t cap, uint32_t *result) {
    Stream *s = p;
    s->next_in = (void *)src; s->avail_in = n;
    s->next_out = out; s->avail_out = cap;
    int status = INFLATE(s);
    result[0] = n-s->avail_in; result[1] = cap-s->avail_out;
    result[2] = (uint32_t)s->data_type;
    return status;
}
uint32_t oracle_history(void *p, uint8_t *out) {
    uint32_t n = 0;
    if (DICT((Stream *)p,out,&n) != Z_OK) abort();
    return n;
}
