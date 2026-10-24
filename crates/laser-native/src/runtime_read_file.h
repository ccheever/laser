#include <sys/stat.h>

/* @ref LLP 0007#build-8-streaming-input--2026-10-24 — P67: read(2) fills the owned buffer without sticky stdio state */
typedef struct { uint64_t rc; int fd; size_t at, len; uint8_t buffer[8192]; } lsr_read_file;
typedef struct { lsr_host_result host; lsr_read_file *file; bool some; } lsr_file_result;
static void lsr_close_file(lsr_read_file **x) {
    if (*x && (*x)->fd >= 0) { close((*x)->fd); (*x)->fd = -1; }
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
    if (!S_ISREG(meta.st_mode)) {
        close(r.host.fd); r.host = lsr_host_error(5);
        r.host.message = lsr_buf_lit("not a regular file", sizeof("not a regular file") - 1); return r;
    }
    r.file = lsr_alloc(sizeof(lsr_read_file));
    *r.file = (lsr_read_file){ .rc = 1, .fd = r.host.fd };
    return r;
}
static int lsr_file_live(lsr_read_file **x) {
    if (!*x || (*x)->fd < 0) lsr_trap("E_USE_AFTER_MOVE", "ReadFile is closed");
    return (*x)->fd;
}
static int lsr_file_fill(lsr_read_file *x) {
    if (x->at == x->len) {
        ssize_t n;
        do { n = read(x->fd, x->buffer, sizeof x->buffer); } while (n < 0 && errno == EINTR);
        if (n < 0) return errno;
        x->at = 0; x->len = (size_t)n;
    }
    return 0;
}
/* Caller storage survives EOF and errors; logical contents are empty on either. */
static lsr_file_result lsr_file_line_into(lsr_read_file **x, lsr_buf *out) {
    (void)lsr_file_live(x);
    lsr_file_result r = { .host = lsr_host_error(-1) };
    out->len = 0;
    bool overflow = false;
    for (;;) {
        int err = lsr_file_fill(*x);
        if (err) { out->len = 0; r.host = lsr_host_io(err); return r; }
        size_t available = (*x)->len - (*x)->at;
        if (!available) break;
        const uint8_t *start = (*x)->buffer + (*x)->at;
        const uint8_t *end = memchr(start, '\n', available);
        size_t n = end ? (size_t)(end - start) : available;
        r.some = true;
        if (n > 1048576 - out->len) overflow = true;
        if (!overflow && n) {
            if (out->len + n > out->cap) out->ptr = lsr_grow(out->ptr, &out->cap, out->len + n, 1);
            memcpy(out->ptr + out->len, start, n); out->len += n;
        }
        (*x)->at += n + (end != NULL);
        if (end) break;
    }
    if (overflow) {
        out->len = 0; r.host = lsr_host_error(5);
        r.host.message = lsr_buf_lit("line exceeds 1048576 bytes", sizeof("line exceeds 1048576 bytes") - 1);
    }
    return r;
}
static lsr_file_result lsr_file_line(lsr_read_file **x) {
    lsr_buf out = {0};
    lsr_file_result r = lsr_file_line_into(x, &out);
    if (r.host.error < 0) r.host.value = out; else drop_buf(&out);
    return r;
}
static lsr_file_result lsr_file_read(lsr_read_file **x, uint64_t max) {
    (void)lsr_file_live(x);
    lsr_file_result r = { .host = lsr_host_error(-1) };
    while (r.host.value.len < max) {
        int err = lsr_file_fill(*x);
        if (err) { drop_buf(&r.host.value); r.host = lsr_host_io(err); return r; }
        size_t available = (*x)->len - (*x)->at;
        if (!available) break;
        uint64_t left = max - r.host.value.len;
        size_t n = (size_t)(left < available ? left : available);
        r.host.value.ptr = lsr_grow(r.host.value.ptr, &r.host.value.cap, r.host.value.len + n, 1);
        memcpy(r.host.value.ptr + r.host.value.len, (*x)->buffer + (*x)->at, n); r.host.value.len += n;
        (*x)->at += n;
    }
    return r;
}
