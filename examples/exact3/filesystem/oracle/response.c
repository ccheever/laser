// The direct operate entry must publish both the start and the length.
// This vector refuses before any host effect, so its completion log is empty.
#include "trial.h"
#include <string.h>

bool direct_reply(LaserSliceU8 input, LaserSliceU8 expected) {
    FsSession session = {0};
    FsIo q = {0};
    uint8_t bytes[4096] = {0};
    LaserSliceU8 empty = {0};
    LaserSliceU64 log = {0};
    LaserMutSliceU8 b = {bytes, sizeof(bytes)};
    uint32_t status = laser_fs_api(&session, 19, 11, 0, 0, input, empty,
                                   empty, empty, log, b, 7, false, &q);
    return status == 0 && q.op == 0 && q.err == 0 && q.b == expected.len &&
           q.a <= b.len && q.b <= b.len - q.a &&
           memcmp(bytes + q.a, expected.ptr, q.b) == 0;
}
