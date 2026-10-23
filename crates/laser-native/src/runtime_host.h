#include <errno.h>
#include <sys/stat.h>

/* @ref LLP 0007#q2-lexer-native--2026-10-23 — host roots are absolute and
 * canonical; relative names normalize before containment is checked, as Pilot. */
typedef struct { int error; lsr_buf value, message; } lsr_host_result;
static lsr_host_result lsr_host_error(int tag) {
    return (lsr_host_result){ .error = tag };
}
static lsr_host_result lsr_host_io(int err) {
    int tag = err == ENOENT ? 0 : err == EACCES || err == EPERM ? 1 : err == EEXIST ? 2 : err == ENOTDIR ? 4 : 5;
    lsr_host_result r = lsr_host_error(tag);
    if (tag == 5) {
        const char *message = strerror(err);
        size_t n = strlen(message) + 40;
        char *text = lsr_alloc(n);
        int len = snprintf(text, n, "%s (os error %d)", message, err);
        r.message = lsr_buf_lit(text, (uint64_t)len);
        free(text);
    }
    return r;
}
static char *lsr_cstr(lsr_buf *s) {
    char *out = lsr_alloc((size_t)s->len + 1);
    if (s->len) memcpy(out, s->ptr, (size_t)s->len);
    out[s->len] = 0;
    return out;
}
static bool lsr_env_get(lsr_buf *key, lsr_buf *out) {
    if (!key->len || memchr(key->ptr, 0, (size_t)key->len) || memchr(key->ptr, '=', (size_t)key->len)) return false;
    char *k = lsr_cstr(key);
    const char *value = getenv(k);
    free(k);
    uint64_t bad;
    if (!value || !lsr_utf8((const uint8_t *)value, strlen(value), &bad)) return false;
    *out = lsr_buf_lit(value, strlen(value));
    return true;
}
/* Pilot's canonical root is a lossy UTF-8 display path in v0. */
static lsr_buf lsr_path_text(const char *path) {
    const uint8_t *s = (const uint8_t *)path;
    uint64_t n = strlen(path), i = 0;
    lsr_buf out = {0};
    while (i < n) {
        uint64_t valid;
        if (lsr_utf8(s + i, n - i, &valid)) valid = n - i;
        for (uint64_t j = 0; j < valid; j++) push_buf(&out, s[i + j]);
        i += valid;
        if (i == n) break;
        uint8_t lead = s[i];
        uint64_t width = lead >= 0xc2 && lead <= 0xdf ? 2 : lead >= 0xe0 && lead <= 0xef ? 3 : lead >= 0xf0 && lead <= 0xf4 ? 4 : 1;
        uint64_t skip = 1;
        while (skip < width && i + skip < n) {
            uint8_t next = s[i + skip];
            if ((next & 0xc0) != 0x80 || (skip == 1 &&
                ((lead == 0xe0 && next < 0xa0) || (lead == 0xed && next >= 0xa0) ||
                 (lead == 0xf0 && next < 0x90) || (lead == 0xf4 && next >= 0x90)))) break;
            skip++;
        }
        i += skip;
        push_buf(&out, 0xef); push_buf(&out, 0xbf); push_buf(&out, 0xbd);
    }
    return out;
}
static lsr_host_result lsr_read_dir(lsr_buf *path) {
    if (!path->len || path->ptr[0] != '/') return lsr_host_error(3);
    if (memchr(path->ptr, 0, (size_t)path->len)) {
        lsr_host_result r = lsr_host_error(5);
        r.message = lsr_buf_lit("file name contained an unexpected NUL byte", 42);
        return r;
    }
    char *text = lsr_cstr(path);
    char *resolved = realpath(text, NULL);
    int err = errno;
    free(text);
    if (!resolved) return lsr_host_io(err);
    struct stat info;
    bool dir = stat(resolved, &info) == 0 && S_ISDIR(info.st_mode);
    lsr_host_result r = lsr_host_error(dir ? -1 : 4);
    if (dir) r.value = lsr_path_text(resolved);
    free(resolved);
    return r;
}
static lsr_host_result lsr_dir_read(lsr_buf *base, lsr_buf *name) {
    if (name->len && (name->ptr[0] == '/' || memchr(name->ptr, 0, (size_t)name->len) || memchr(name->ptr, '\\', (size_t)name->len))) return lsr_host_error(3);
    char *relative = lsr_cstr(name);
    size_t *ends = lsr_alloc(((size_t)name->len + 1) * sizeof(size_t));
    size_t depth = 0, len = 0;
    for (size_t start = 0; start < name->len;) {
        size_t end = start;
        while (end < name->len && name->ptr[end] != '/') end++;
        size_t n = end - start;
        if (!n || (n == 1 && name->ptr[start] == '.')) {}
        else if (n == 2 && name->ptr[start] == '.' && name->ptr[start + 1] == '.') {
            if (!depth) { free(relative); free(ends); return lsr_host_error(3); }
            len = ends[--depth];
        } else {
            ends[depth++] = len;
            if (len) relative[len++] = '/';
            memcpy(relative + len, name->ptr + start, n); len += n;
        }
        start = end + 1;
    }
    relative[len] = 0;
    free(ends);
    char *root = lsr_cstr(base);
    size_t root_len = (size_t)base->len;
    size_t prefix = root_len;
    while (prefix && root[prefix - 1] == '/') prefix--;
    char *target = lsr_alloc(root_len + len + 2);
    if (len) snprintf(target, root_len + len + 2, "%.*s/%s", (int)prefix, root, relative);
    else memcpy(target, root, root_len + 1);
    free(relative);
    struct stat info;
    char *resolved = NULL;
    if (stat(target, &info) == 0) resolved = realpath(target, NULL);
    else {
        char *slash = strrchr(target, '/');
        if (slash) {
            char *leaf = slash + 1;
            char saved = *slash; *slash = 0;
            char *parent = realpath(slash == target ? "/" : target, NULL);
            *slash = saved;
            if (parent) {
                resolved = lsr_alloc(strlen(parent) + strlen(leaf) + 2);
                sprintf(resolved, "%s/%s", parent, leaf); free(parent);
            }
        }
    }
    int resolve_error = errno;
    free(target);
    if (!resolved) { int err = resolve_error; free(root); return lsr_host_io(err); }
    bool inside = root_len == 1 || (!strncmp(root, resolved, root_len) && (resolved[root_len] == 0 || resolved[root_len] == '/'));
    free(root);
    if (!inside) { free(resolved); return lsr_host_error(3); }
    FILE *file = fopen(resolved, "rb");
    int open_error = errno;
    free(resolved);
    if (!file) return lsr_host_io(open_error);
    lsr_host_result r = lsr_host_error(-1);
    uint8_t chunk[8192];
    size_t n;
    while ((n = fread(chunk, 1, sizeof chunk, file))) {
        r.value.ptr = lsr_grow(r.value.ptr, &r.value.cap, r.value.len + n, 1);
        memcpy(r.value.ptr + r.value.len, chunk, n); r.value.len += n;
    }
    if (ferror(file)) { int err = errno; drop_buf(&r.value); r = lsr_host_io(err); }
    fclose(file);
    return r;
}
