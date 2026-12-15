// Test-only link wrappers. A byte records a return from the generated
// entry point, including completed refusals. Suspensions do not count.
#define laser_fs_api actual_fs_api
#define laser_fs_step actual_fs_step
#define laser_fs_resident actual_fs_resident
#include "fs.h"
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
