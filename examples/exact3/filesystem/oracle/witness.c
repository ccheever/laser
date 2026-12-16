// Test-only link wrappers. A byte records a return from the generated
// entry point, including completed refusals. Suspensions do not count.
#define laser_fs_api actual_fs_api
#define laser_fs_step actual_fs_step
#define laser_fs_resident actual_fs_resident
#define laser_fs_terminal actual_fs_terminal
#define laser_fs_directory_bound actual_fs_directory_bound
#define laser_fs_complete actual_fs_complete
#define laser_fs_capacity actual_fs_capacity
#include "fs.h"
#undef laser_fs_capacity
#undef laser_fs_complete
#undef laser_fs_directory_bound
#undef laser_fs_terminal
#undef laser_fs_api
#undef laser_fs_step
#undef laser_fs_resident
#include <stdio.h>
#include <stdlib.h>

static void record(unsigned op) {
    const char *path = getenv("FS_WITNESS");
    if (path == NULL) return;
    FILE *f = fopen(path, "ab");
    if (!f || fputc(op, f) == EOF || fclose(f)) abort();
}

uint32_t laser_fs_api(FsSession *session, uint32_t op, uint32_t fd, uint32_t arg,
                     uint64_t limit, LaserSliceU8 name, LaserSliceU8 aux,
                     LaserSliceU8 data, LaserSliceU8 token, LaserSliceU64 log,
                     LaserMutSliceU8 b, uint32_t pid, bool mac, FsIo *q) {
    uint32_t status = actual_fs_api(session, op, fd, arg, limit, name, aux,
                                   data, token, log, b, pid, mac, q);
    if (!status && op == 14 && getenv("FS_CHALLENGE")) {
        // The probe walks one ordinary file. Perturb its path and the
        // final success independently of the OS effects and entry count.
        if (q->op == 19) {
            if (q->a >= b.len || b.len - q->a <= 4 || b.ptr[q->a + 4] != 'p') abort();
            b.ptr[q->a + 4] = 'P';
        }
        if (!q->op && !q->err) q->err = 5;
    }
    if (!status && !q->op) record(op);
    return status;
}

uint32_t laser_fs_step(FsSession *session, LaserSliceU8 line, LaserSliceU64 log,
                      LaserMutSliceU8 b, uint32_t pid, bool reads, bool eof,
                      bool mac, FsIo *q) {
    uint32_t status = actual_fs_step(session, line, log, b, pid, reads, eof, mac, q);
    if (!status && !q->op && !eof) record(21);
    return status;
}

uint32_t laser_fs_resident(LaserSliceU8 arg, bool *out) {
    uint32_t status = actual_fs_resident(arg, out);
    if (!status) record(22);
    return status;
}

uint32_t laser_fs_directory_bound(uint64_t limit, uint32_t *out) {
    uint32_t status = actual_fs_directory_bound(limit, out);
    if (!status) record(23);
    return status;
}

uint32_t laser_fs_complete(const FsIo *q, LaserSliceU64 row, LaserMutSliceU64 log,
                           LaserMutSliceU8 bytes, FsIo *next) {
    uint32_t status = actual_fs_complete(q, row, log, bytes, next);
    if (!status) record(24);
    return status;
}

uint32_t laser_fs_terminal(uint32_t code, uint32_t event, uint32_t line, uint32_t column,
                          LaserSliceU8 message, LaserMutSliceU8 b, FsIo *q) {
    uint32_t status = actual_fs_terminal(code, event, line, column, message, b, q);
    if (!status && !q->op) record(25);
    return status;
}

uint32_t laser_fs_capacity(uint32_t old, uint32_t minimum, uint32_t *out) {
    uint32_t status = actual_fs_capacity(old, minimum, out);
    if (!status) record(26);
    return status;
}
