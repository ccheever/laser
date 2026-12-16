#ifndef EXACT_FS_NT_DRIVER_H
#define EXACT_FS_NT_DRIVER_H
#include "fs_nt.h"

// Win64. The caller retains root. A non-null output transfers once to the
// caller, who must close it. Zero means the K job finished, check job.status.
// A nonzero return is an ABI/transport failure, discard the job.
uint32_t fs_nt_run(void *root, uint32_t slot, uint32_t generation, uint32_t kind,
                   uint64_t ticket, const uint8_t *path, uint32_t bytes,
                   FsNtJob *job, void **output);

// For callers driving one effect at a time. Initialize handles to
// {borrowed_root, NULL, NULL} and call only on the current K request.
uint32_t fs_nt_issue(const FsNtJob *job, const uint8_t *path, uint32_t bytes,
                     void **handles, FsNtReply *reply);
#endif
