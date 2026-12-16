// Link the real transport to deterministic NT calls. Each opened handle
// has its own identity. The borrowed root must stay live on every branch.
#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "../shared/fs_nt_driver.c"

enum { ROOT, SUB, FILE_ID, POINT, BAD_INFO, DIRECTORY, COUNT };
static int held[COUNT], opens, closes, queries;
static uint32_t last;
static int handle(void *h) {
    for (int i = 0; i < COUNT; i++) if (h == &held[i] && held[i]) return i;
    assert(0);
    return -1;
}

int32_t NtCreateFile(void **out, uint32_t access, NtAttributes *a, NtIo *io,
                     int64_t *size, uint32_t flags, uint32_t share, uint32_t disp,
                     uint32_t options, void *ea, uint32_t bytes) {
    assert(a->length == 48 && a->flags == 64 && !a->security && !a->quality);
    assert(io && !size && flags == 128 && share == 7 && disp == 1 && !ea && !bytes);
    assert(a->name->maximum == a->name->length && a->name->length == 2);
    int parent = handle(a->root);
    int name = a->name->buffer[0];
    assert(parent == ROOT || parent == SUB);
    assert((options & 0x200020) == 0x200020 && (access & 0x100080) == 0x100080);
    ++opens;
    if (name == 'm') return -1;
    int id = FILE_ID;
    if (name == 'a') id = SUB;
    else if (name == 'p') id = POINT;
    else if (name == 'e') id = BAD_INFO;
    else if (name == 'd') id = DIRECTORY;
    else assert(name == 'x');
    if (id == SUB || id == DIRECTORY) {
        assert(access == 0x1000a1 && options == 0x200021 && parent == ROOT);
    } else if (id == FILE_ID) {
        assert(options == 0x200020 && (access == 0x100081 || access == 0x100080));
        assert(parent == SUB || (parent == ROOT && access == 0x100080));
    }
    assert(!held[id]);
    held[id] = 1;
    *out = &held[id];
    return 0;
}
uint32_t RtlNtStatusToDosError(int32_t s) { assert(s == -1); return 2; }
uint32_t GetLastError(void) { return last; }
int32_t GetFileInformationByHandle(void *h, NtInfo *out) {
    int id = handle(h);
    queries++;
    if (id == BAD_INFO) { last = 5; return 0; }
    *out = (NtInfo){.flags = id == POINT ? 1040 : id == FILE_ID ? 128 : 16,
                    .volume = 77, .index_high = 1, .index_low = (uint32_t)id, .size_low = 7};
    return 1;
}
int32_t GetFileInformationByHandleEx(void *h, uint32_t cls, void *out, uint32_t size) {
    assert(handle(h) == FILE_ID && cls == 0 && size == 40);
    *(NtBasic *)out = (NtBasic){.written = -75, .changed = 32};
    return 1;
}
int32_t CloseHandle(void *h) {
    int id = handle(h);
    assert(id != ROOT);
    held[id] = 0;
    closes++;
    return 1;
}

static unsigned tested;
static void check(const char *name, uint32_t kind, uint32_t status, uint32_t error,
                  int result, int expected_opens, int expected_queries) {
    uint8_t bytes[64] = {0};
    for (size_t i = 0; name[i]; ++i) bytes[i*2] = (uint8_t)name[i];
    FsNtJob job;
    void *out = NULL;
    opens = closes = queries = 0;
    held[ROOT] = 1;
    assert(!fs_nt_run(&held[ROOT], 5, 6, kind, 100, bytes,
                      (uint32_t)strlen(name)*2, &job, &out));
    assert(!job.op && !job.child && !job.parent && !job.result && held[ROOT]);
    assert(job.status == status && job.error == error);
    assert(job.held.volume == 77 && job.held.number == (1ULL << 32));
    assert(opens == expected_opens && queries == expected_queries);
    if (result) {
        assert(handle(out) == result && job.info.number == (1ULL << 32) + result);
        if (kind == 3) assert(job.info.written == -75 && job.info.changed == 32);
        CloseHandle(out);
    } else assert(!out);
    assert(closes == opens - (error == 2));
    for (int i = 1; i < COUNT; ++i) assert(!held[i]);
    tested++;
}
int main(void) {
    check("", 0, 0, 0, 0, 0, 1);
    check("d", 1, 0, 0, DIRECTORY, 1, 2);
    check("a/x", 2, 0, 0, FILE_ID, 2, 3);
    check("x", 3, 0, 0, FILE_ID, 1, 2);
    check("a\\x", 3, 1, 0, 0, 0, 1);
    check("a/x", 1, 1, 0, 0, 0, 1);
    check("p/x", 2, 4, 0, 0, 1, 2);
    check("a/p", 2, 4, 0, 0, 2, 3);
    check("a/e", 2, 7, 5, 0, 2, 3);
    check("a/m", 2, 7, 2, 0, 2, 2);
    check("m/CON", 2, 1, 0, 0, 0, 1);
    check("m/../x", 2, 1, 0, 0, 0, 1);
    printf("%u scripted NT jobs passed\n", tested);
}
