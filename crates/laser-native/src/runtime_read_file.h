#include <sys/stat.h>

/* @ref LLP 0007#build-8-streaming-input--2026-10-24 — P67: stdio buffers the pinned file, never the whole input */
typedef struct { uint64_t rc; FILE *file; size_t at, len; uint8_t buffer[8192]; } lsr_read_file;
typedef struct { lsr_host_result host; lsr_read_file *file; bool some; } lsr_file_result;
static void lsr_close_file(lsr_read_file **x) {
    if (*x && (*x)->file) { fclose((*x)->file); (*x)->file = NULL; }
}
static void drop_lsr_read_file(lsr_read_file **x) {
    if (*x && --(*x)->rc == 0) { lsr_close_file(x); free(*x); }
    *x = NULL;
}
static lsr_read_file *clone_lsr_read_file(lsr_read_file **x) {
    if (*x) (*x)->rc++;
    return *x;
}
static bool eq_lsr_read_file(lsr_read_file **a, lsr_read_file **b) { return *a == *b; }
static int cmp_lsr_read_file(lsr_read_file **a, lsr_read_file **b) { return lsr_cmp((uintptr_t)*a, (uintptr_t)*b); }
static lsr_file_result lsr_file_open(lsr_dir **base, lsr_buf *name) {
    lsr_file_result r = { .host = lsr_dir_resolve(base, name) };
    if (r.host.error >= 0) return r;
    struct stat meta;
    if (fstat(r.host.fd, &meta) < 0) {
        int err = errno; close(r.host.fd); r.host = lsr_host_io(err); return r;
    }
    if (S_ISDIR(meta.st_mode)) {
        close(r.host.fd); r.host = lsr_host_error(5);
        r.host.message = lsr_buf_lit("cannot read a directory", sizeof("cannot read a directory") - 1); return r;
    }
    FILE *file = fdopen(r.host.fd, "rb");
    if (!file) { int err = errno; close(r.host.fd); r.host = lsr_host_io(err); return r; }
    setvbuf(file, NULL, _IONBF, 0);
    r.file = lsr_alloc(sizeof(lsr_read_file));
    *r.file = (lsr_read_file){ .rc = 1, .file = file };
    return r;
}
static FILE *lsr_file_live(lsr_read_file **x) {
    if (!*x || !(*x)->file) lsr_trap("E_USE_AFTER_MOVE", "ReadFile is closed");
    return (*x)->file;
}
static size_t lsr_file_fill(lsr_read_file *x) {
    if (x->at == x->len) { x->at = 0; x->len = fread(x->buffer, 1, sizeof x->buffer, x->file); }
    return x->len - x->at;
}
static lsr_file_result lsr_file_line(lsr_read_file **x) {
    FILE *file = lsr_file_live(x);
    lsr_file_result r = { .host = lsr_host_error(-1) };
    bool overflow = false;
    size_t available;
    while ((available = lsr_file_fill(*x))) {
        const uint8_t *start = (*x)->buffer + (*x)->at;
        const uint8_t *end = memchr(start, '\n', available);
        size_t n = end ? (size_t)(end - start) : available;
        r.some = true;
        if (n > 1048576 - r.host.value.len) overflow = true;
        if (!overflow && n) {
            r.host.value.ptr = lsr_grow(r.host.value.ptr, &r.host.value.cap, r.host.value.len + n, 1);
            memcpy(r.host.value.ptr + r.host.value.len, start, n); r.host.value.len += n;
        }
        (*x)->at += n + (end != NULL);
        if (end) break;
    }
    if (ferror(file)) { int err = errno; drop_buf(&r.host.value); r.host = lsr_host_io(err); }
    else if (overflow) {
        drop_buf(&r.host.value); r.host = lsr_host_error(5);
        r.host.message = lsr_buf_lit("line exceeds 1048576 bytes", sizeof("line exceeds 1048576 bytes") - 1);
    }
    return r;
}
static lsr_file_result lsr_file_read(lsr_read_file **x, uint64_t max) {
    FILE *file = lsr_file_live(x);
    lsr_file_result r = { .host = lsr_host_error(-1) };
    size_t available;
    while (r.host.value.len < max && (available = lsr_file_fill(*x))) {
        uint64_t left = max - r.host.value.len;
        size_t n = (size_t)(left < available ? left : available);
        r.host.value.ptr = lsr_grow(r.host.value.ptr, &r.host.value.cap, r.host.value.len + n, 1);
        memcpy(r.host.value.ptr + r.host.value.len, (*x)->buffer + (*x)->at, n); r.host.value.len += n;
        (*x)->at += n;
    }
    if (ferror(file)) { int err = errno; drop_buf(&r.host.value); r.host = lsr_host_io(err); }
    return r;
}
