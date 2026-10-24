#include <errno.h>
#include <fcntl.h>
#include <unistd.h>
#include <limits.h>

#if defined(O_SEARCH)
#define LSR_SEARCH O_SEARCH
#elif defined(O_PATH)
#define LSR_SEARCH O_PATH
#elif defined(__linux__)
/* O_PATH is hidden by strict X/Open feature selection; its Linux ABI is fixed. */
#define LSR_SEARCH 010000000
#else
#define LSR_SEARCH O_RDONLY
#endif
static unsigned lsr_symlink_limit(void) {
#ifdef SYMLOOP_MAX
    return SYMLOOP_MAX;
#elif defined(_SC_SYMLOOP_MAX)
    long limit = sysconf(_SC_SYMLOOP_MAX);
    if (limit > 0) return (unsigned)limit;
#endif
#ifdef __APPLE__
    return 32;
#else
    return 40;
#endif
}

typedef struct lsr_entry { lsr_buf key, value; bool directory, unlinked; uint64_t handles; struct lsr_entry *next; } lsr_entry;
typedef struct { uint64_t rc; bool host; char *cwd; int count; char **values; lsr_entry *env, *files, *output, *args, **output_tail; } lsr_caps;
static void drop_lsr_caps(lsr_caps **x);
static lsr_caps *clone_lsr_caps(lsr_caps **x);
typedef struct { uint64_t rc; int fd; char *path; lsr_caps *fake; lsr_entry *node; bool write; } lsr_dir;
typedef struct { int error; lsr_buf value, message; lsr_dir *dir; lsr_entry *entries; } lsr_host_result;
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
    if (s->len) memcpy(out, buf_data(s), (size_t)s->len);
    out[s->len] = 0;
    return out;
}
static bool lsr_env_get(lsr_buf *key, lsr_buf *out) {
    if (!key->len || memchr(buf_data(key), 0, (size_t)key->len) || memchr(buf_data(key), '=', (size_t)key->len)) return false;
    char *k = lsr_cstr(key);
    const char *value = getenv(k);
    free(k);
    uint64_t bad;
    if (!value || !lsr_utf8((const uint8_t *)value, strlen(value), &bad)) return false;
    *out = lsr_buf_lit(value, strlen(value));
    return true;
}
static void lsr_entries_drop(lsr_entry *e) {
    while (e) { lsr_entry *next=e->next; drop_buf(&e->key); drop_buf(&e->value); free(e); e=next; }
}
/* Directory names and open handles own separate references to fake nodes. */
static void lsr_entry_retire(lsr_entry **head, lsr_entry *e) {
    e->unlinked=true;
    if (!e->handles) {
        lsr_entry **at=head; while (*at!=e) at=&(*at)->next;
        *at=e->next; e->next=NULL; lsr_entries_drop(e);
    }
}
static void drop_lsr_caps(lsr_caps **x) {
    if (*x && --(*x)->rc == 0) { free((*x)->cwd); lsr_entries_drop((*x)->env); lsr_entries_drop((*x)->files); lsr_entries_drop((*x)->output); lsr_entries_drop((*x)->args); free(*x); }
    *x=NULL;
}
static lsr_caps *clone_lsr_caps(lsr_caps **x) { if (*x) (*x)->rc++; return *x; }
static bool eq_lsr_caps(lsr_caps **a, lsr_caps **b) { (void)a; (void)b; return true; }
static int cmp_lsr_caps(lsr_caps **a, lsr_caps **b) { (void)a; (void)b; return 0; }

/* A Dir owns its root descriptor; clones share it and the last drop closes it.
 * @ref LLP 0007#q2-lexer-native--2026-10-23 — P45, never reopen a checked name */
static void drop_lsr_dir(lsr_dir **x) {
    if (*x && --(*x)->rc == 0) { if ((*x)->fake) {
        lsr_entry *node=(*x)->node;
        if (--node->handles==0 && node->unlinked) lsr_entry_retire(&(*x)->fake->files,node);
        drop_lsr_caps(&(*x)->fake);
    } else close((*x)->fd); free((*x)->path); free(*x); }
    *x = NULL;
}
static lsr_dir *clone_lsr_dir(lsr_dir **x) {
    if (*x) (*x)->rc++;
    return *x;
}
static bool eq_lsr_dir(lsr_dir **a, lsr_dir **b) {
    return *a == *b || (*a && *b && !strcmp((*a)->path, (*b)->path));
}
static int cmp_lsr_dir(lsr_dir **a, lsr_dir **b) {
    if (!*a || !*b) return lsr_cmp((uintptr_t)*a, (uintptr_t)*b);
    return strcmp((*a)->path, (*b)->path);
}
/* Canonical spelling is used only at acquisition and for absolute link text.
 * Walking it without following links closes the acquisition check/open hole. */
static int lsr_open_root(char *path) {
    int fd = open("/", LSR_SEARCH | O_DIRECTORY | O_CLOEXEC);
    if (fd < 0) return -1;
    char *part = path + 1;
    while (*part) {
        char *end = strchr(part, '/');
        if (end) *end = 0;
        int next = openat(fd, part, LSR_SEARCH | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
        int err = errno;
        if (end) *end = '/';
        close(fd);
        if (next < 0) { errno = err; return -1; }
        fd = next;
        if (!end) break;
        part = end + 1;
    }
    return fd;
}
static lsr_host_result lsr_read_dir(lsr_buf *path) {
    if (!path->len || buf_data(path)[0] != '/') return lsr_host_error(3);
    if (memchr(buf_data(path), 0, (size_t)path->len)) {
        lsr_host_result r = lsr_host_error(5);
        r.message = lsr_buf_lit("file name contained an unexpected NUL byte", 42);
        return r;
    }
    char *text = lsr_cstr(path);
    char *resolved = realpath(text, NULL);
    int err = errno;
    free(text);
    if (!resolved) return lsr_host_io(err);
    int fd = lsr_open_root(resolved);
    err = errno;
    if (fd < 0) { free(resolved); return lsr_host_io(err); }
    lsr_host_result r = lsr_host_error(-1);
    r.dir = lsr_alloc(sizeof(lsr_dir));
    *r.dir = (lsr_dir){ .rc = 1, .fd = fd, .path = resolved };
    return r;
}
static char *lsr_readlink(int fd, const char *name) {
    size_t cap = 256;
    char *text = lsr_alloc(cap + 1);
    for (;;) {
        ssize_t n = readlinkat(fd, name, text, cap);
        if (n < 0) { int err = errno; free(text); errno = err; return NULL; }
        if ((size_t)n < cap) { text[n] = 0; return text; }
        free(text); cap *= 2; text = lsr_alloc(cap + 1);
    }
}
static lsr_host_result lsr_read_fd(int fd) {
    FILE *file = fdopen(fd, "rb");
    if (!file) { int err = errno; close(fd); return lsr_host_io(err); }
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
static lsr_host_result lsr_dir_read(lsr_dir **base, lsr_buf *name) {
    if (name->len && (buf_data(name)[0] == '/' || memchr(buf_data(name), 0, (size_t)name->len) || memchr(buf_data(name), '\\', (size_t)name->len))) return lsr_host_error(3);
    char *relative = lsr_cstr(name);
    size_t *ends = lsr_alloc(((size_t)name->len + 1) * sizeof(size_t));
    size_t depth = 0, len = 0;
    for (size_t start = 0; start < name->len;) {
        size_t end = start;
        while (end < name->len && buf_data(name)[end] != '/') end++;
        size_t n = end - start;
        if (!n || (n == 1 && buf_data(name)[start] == '.')) {}
        else if (n == 2 && buf_data(name)[start] == '.' && buf_data(name)[start + 1] == '.') {
            if (!depth) { free(relative); free(ends); return lsr_host_error(3); }
            len = ends[--depth];
        } else {
            ends[depth++] = len;
            if (len) relative[len++] = '/';
            memcpy(relative + len, buf_data(name) + start, n); len += n;
        }
        start = end + 1;
    }
    relative[len] = 0;
    free(ends);
    uint64_t cap = 0;
    int *dirs = lsr_grow(NULL, &cap, 1, sizeof(int));
    dirs[0] = (*base)->fd;
    depth = 0;
    unsigned links = 0, limit = lsr_symlink_limit();
    char *todo = relative;
    lsr_host_result r;
    for (;;) {
        char *part = todo;
        char *end = strchr(part, '/');
        char *rest = end ? end + 1 : part + strlen(part);
        if (end) *end = 0;
        if (!*part || !strcmp(part, ".")) {
            if (!end) {
                int fd = openat(dirs[depth], ".", O_RDONLY | O_NOFOLLOW | O_CLOEXEC);
                r = fd < 0 ? lsr_host_io(errno) : lsr_read_fd(fd);
                break;
            }
        } else if (!strcmp(part, "..")) {
            if (!depth) { r = lsr_host_error(3); break; }
            close(dirs[depth--]);
        } else {
            int fd = openat(dirs[depth], part, O_NOFOLLOW | O_CLOEXEC | (end ? LSR_SEARCH | O_DIRECTORY : O_RDONLY));
            if (fd >= 0) {
                if (!end) { r = lsr_read_fd(fd); break; }
                dirs = lsr_grow(dirs, &cap, depth + 2, sizeof(int));
                dirs[++depth] = fd;
            } else {
                int err = errno;
                // Reading link text after a failed no-follow open is safe even if
                // another process replaces it: the text is walked without authority.
                char *target = lsr_readlink(dirs[depth], part);
                if (!target) { r = lsr_host_io(err); break; }
                if (++links > limit) { free(target); r = lsr_host_io(ELOOP); break; }
                /* A dangling leaf follows Pilot's NotFound fallback, even when
                 * its target text escapes. This probe never opens file contents
                 * or grants authority to the subsequent no-follow walk. */
                if (faccessat(dirs[depth], part, F_OK, 0) < 0) {
                    int err = errno; free(target); r = lsr_host_io(err); break;
                }
                char *suffix = target;
                if (*target == '/') {
                    size_t root_len = strlen((*base)->path);
                    if (root_len == 1) suffix++;
                    else if (!strncmp(target, (*base)->path, root_len) && (target[root_len] == 0 || target[root_len] == '/')) {
                        suffix += root_len;
                        if (*suffix == '/') suffix++;
                    } else {
                        /* Host aliases such as /var -> /private/var only translate
                         * link text into a relative suffix. Never open the result
                         * absolutely: its components still use the pinned root. */
                        char *resolved = realpath(target, NULL);
                        int err = errno;
                        free(target);
                        if (!resolved) { r = lsr_host_io(err); break; }
                        target = resolved;
                        if (strncmp(target, (*base)->path, root_len) || (target[root_len] != 0 && target[root_len] != '/')) {
                            free(target); r = lsr_host_error(3); break;
                        }
                        suffix = target + root_len;
                        if (*suffix == '/') suffix++;
                    }
                    while (depth) close(dirs[depth--]);
                }
                size_t n = strlen(suffix) + strlen(rest) + 2;
                char *next = lsr_alloc(n);
                if (end) snprintf(next, n, "%s/%s", suffix, rest);
                else strcpy(next, suffix);
                free(target); free(todo); todo = next;
                continue;
            }
        }
        char *next = lsr_alloc(strlen(rest) + 1);
        strcpy(next, rest); free(todo); todo = next;
    }
    while (depth) close(dirs[depth--]);
    free(dirs); free(todo);
    return r;
}
