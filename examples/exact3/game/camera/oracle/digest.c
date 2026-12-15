#include <stdio.h>
#include <inttypes.h>
#include "camera.h"

int main(void) {
    uint32_t ticks;
    uint64_t expected, actual;
    int rows = 0;
    while (scanf("%" SCNu32 " %" SCNx64, &ticks, &expected) == 2) {
        if (laser_cam_digest(ticks, &actual) || actual != expected) return 1;
        if (ticks == 600 && (laser_cam_camera_digest(&actual) || actual != expected)) return 1;
        printf("%" PRIu32 " %016" PRIx64 "\n", ticks, actual);
        rows++;
    }
    return !feof(stdin) || rows == 0;
}
