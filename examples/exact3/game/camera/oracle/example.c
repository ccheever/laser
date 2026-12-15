// The wasm export and native printer adapt the checked K result.
#ifndef __wasm__
#include <stdio.h>
#include <inttypes.h>
#include "camera.h"
#endif

#ifdef __wasm__
__attribute__((export_name("camera_digest")))
#endif
uint64_t camera_digest(void) {
    uint64_t value;
    if (laser_cam_camera_digest(&value)) __builtin_trap();
    return value;
}

#ifndef __wasm__
int main(void) {
    uint8_t bytes[19];
    uint32_t n;
    if (laser_cam_print((LaserMutSliceU8){bytes, sizeof bytes}, &n)) return 1;
    return n != sizeof bytes || fwrite(bytes, 1, n, stdout) != n;
}
#endif
