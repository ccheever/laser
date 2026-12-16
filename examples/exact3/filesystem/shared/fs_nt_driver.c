// Testable Win64 transport. The K job owns path validation, access,
// no-follow options, reparse checks, identity, release order and transfer.
#include "fs_nt_driver.h"

#ifdef _WIN32
#define FS_NT_IMPORT __declspec(dllimport)
#else
#define FS_NT_IMPORT extern
#endif

// Win64 layouts used by the pinned directory_windows.rs. Keep the driver
// freestanding so the same source can be linked without a Windows SDK.
typedef struct { uint16_t length, maximum; uint16_t *buffer; } NtString;
typedef struct {
    uint32_t length;
    void *root;
    NtString *name;
    uint32_t flags;
    void *security, *quality;
} NtAttributes;
typedef struct { uintptr_t status, information; } NtIo;
typedef struct {
    uint32_t flags, times[6], volume, size_high, size_low, links, index_high, index_low;
} NtInfo;
typedef struct {
    int64_t created, accessed, written, changed;
    uint32_t flags;
} NtBasic;
_Static_assert(sizeof(void *) == 8 && sizeof(NtIo) == 16 && sizeof(NtString) == 16, "Win64");
_Static_assert(sizeof(NtAttributes) == 48 && offsetof(NtAttributes, flags) == 24, "OBJECT_ATTRIBUTES");
_Static_assert(sizeof(NtInfo) == 52 && offsetof(NtInfo, volume) == 28, "BY_HANDLE_FILE_INFORMATION");
_Static_assert(sizeof(NtBasic) == 40 && offsetof(NtBasic, changed) == 24, "FILE_BASIC_INFO");

FS_NT_IMPORT int32_t NtCreateFile(void **, uint32_t, NtAttributes *, NtIo *,
                                 int64_t *, uint32_t, uint32_t, uint32_t,
                                 uint32_t, void *, uint32_t);
FS_NT_IMPORT uint32_t RtlNtStatusToDosError(int32_t);
FS_NT_IMPORT int32_t GetFileInformationByHandle(void *, NtInfo *);
FS_NT_IMPORT int32_t GetFileInformationByHandleEx(void *, uint32_t, void *, uint32_t);
FS_NT_IMPORT int32_t CloseHandle(void *);
FS_NT_IMPORT uint32_t GetLastError(void);

uint32_t fs_nt_issue(const FsNtJob *j, const uint8_t *path, uint32_t bytes,
                     void **handles, FsNtReply *r) {
    if (!j || !handles || !handles[0] || !r || j->length != bytes ||
        j->parent > 2 || j->child > 2 || (!path && bytes)) return 1;
    if (laser_fs_nt_reply(j, r)) return 1;
    if (j->op == 1 || j->op == 3) {
        uint32_t slot = j->op == 1 ? 0 : j->child;
        NtInfo info;
        if (!handles[slot]) return 1;
        if (!GetFileInformationByHandle(handles[slot], &info)) {
            r->error = GetLastError();
        } else {
            r->attributes = info.flags;
            r->volume = info.volume;
            r->index_high = info.index_high;
            r->index_low = info.index_low;
            r->size_high = info.size_high;
            r->size_low = info.size_low;
        }
    } else if (j->op == 2) {
        if (!handles[j->parent] || !j->child || handles[j->child] ||
            j->end > bytes || j->start >= j->end || ((j->start | j->end) & 1) ||
            j->end - j->start > 510) return 1;
        uint16_t name[255];
        uint16_t n = (uint16_t)(j->end - j->start);
        for (uint32_t i = 0; i < n; i += 2)
            name[i/2] = path[j->start+i] | (uint16_t)(path[j->start+i+1] << 8);
        NtString leaf = {n, n, name};
        NtAttributes attr = {sizeof(attr), handles[j->parent], &leaf, 64, NULL, NULL};
        NtIo io;
        void *file = NULL;
        // OBJ_CASE_INSENSITIVE, FILE_ATTRIBUTE_NORMAL, share all, FILE_OPEN.
        int32_t status = NtCreateFile(&file, j->access, &attr, &io, NULL,
                                      128, 7, 1, j->options, NULL, 0);
        if (status < 0) r->error = RtlNtStatusToDosError(status);
        else handles[j->child] = file;
    } else if (j->op == 7) {
        NtBasic basic;
        if (!j->child || !handles[j->child]) return 1;
        if (!GetFileInformationByHandleEx(handles[j->child], 0, &basic, sizeof(basic)))
            r->error = GetLastError();
        else {
            r->written = basic.written;
            r->changed = basic.changed;
        }
    } else if (j->op >= 4 && j->op <= 6) {
        uint32_t slot = j->op == 5 ? j->child : j->parent;
        if (!slot || !handles[slot]) return 1;
        if (!CloseHandle(handles[slot])) r->error = GetLastError();
        handles[slot] = NULL;
    } else return 1;
    return 0;
}

uint32_t fs_nt_run(void *root, uint32_t slot, uint32_t generation, uint32_t kind,
                   uint64_t ticket, const uint8_t *path, uint32_t bytes,
                   FsNtJob *job, void **output) {
    if (!output || !job || !root || (!path && bytes)) return 1;
    *output = NULL;
    void *handles[3] = {root, NULL, NULL};
    LaserSliceU8 input = {path, bytes};
    if (laser_fs_nt_begin(slot, generation, kind, ticket, input, job)) return 1;
    while (job->op) {
        FsNtReply r;
        bool accepted;
        if (fs_nt_issue(job, path, bytes, handles, &r) ||
            laser_fs_nt_complete(job, input, &r, false, &accepted) || !accepted) goto discard;
    }
    uint32_t index;
    if (laser_fs_nt_take(job, &index) || index > 2 ||
        (index && !handles[index]) || (index != 1 && handles[1]) ||
        (index != 2 && handles[2])) goto discard;
    if (index) *output = handles[index];
    return 0;
discard:
    for (unsigned i = 1; i <= 2; ++i)
        if (handles[i]) CloseHandle(handles[i]);
    return 1;
}
