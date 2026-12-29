// The test supplies a temporary file with seven words. Pending bytes are staged
// in a separate slot so the test can replay an exact persistence schedule.
// This models cuts in a protocol, not the host filesystem's crash semantics.
#include <stdint.h>
#include <stdlib.h>
#include <unistd.h>

enum { ACTIVE, STAGED, SAVED, SELECTED, FAIL, REOPENED, ORIGINAL };

static uint32_t load(int fd, unsigned slot) {
    uint32_t v;
    if (pread(fd, &v, sizeof v, slot * sizeof v) != sizeof v) abort();
    return v;
}

static void store(int fd, unsigned slot, uint32_t v) {
    if (pwrite(fd, &v, sizeof v, slot * sizeof v) != sizeof v) abort();
}

uint32_t file_step(uint32_t fd, uint32_t op, uint32_t x) {
    switch (op) {
    case 0:
        if (load(fd, FAIL) == 1) {
            store(fd, STAGED, x & 65535);
            return 1;
        }
        store(fd, STAGED, x);
        break;
    case 1:
        if (load(fd, FAIL) == 3 && load(fd, SELECTED)) return 3;
        if (load(fd, FAIL) == 2 && !load(fd, SELECTED)) {
            uint32_t pending = load(fd, STAGED);
            for (unsigned i = 0; i != 4; ++i) {
                if (x & (1u << i)) {
                    uint32_t mask = 255u << (8*i);
                    store(fd, SAVED, (load(fd, SAVED) & ~mask) | (pending & mask));
                }
            }
            return 2;
        }
        store(fd, SAVED, load(fd, STAGED));
        if (load(fd, SELECTED)) store(fd, ACTIVE, 1);
        if (fsync(fd)) abort();
        break;
    case 2:
        store(fd, SELECTED, 1);
        break;
    case 3: {
        uint32_t saved = load(fd, SAVED);
        uint32_t pending = load(fd, STAGED);
        for (unsigned i = 0; i != 4; ++i) {
            if (x & (1u << i)) saved = (saved & ~(255u << (8*i))) | (pending & (255u << (8*i)));
        }
        uint32_t current = load(fd, ACTIVE);
        if (load(fd, SELECTED) && (x & 16)) current = 1;
        store(fd, REOPENED, current == 1 ? saved : load(fd, ORIGINAL));
        return load(fd, REOPENED);
    }
    default: abort();
    }
    return 0;
}
