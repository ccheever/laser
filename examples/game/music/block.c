// Generated bindings require disjoint destinations. Keep the three
// buffers separate even though only one of the calls runs at a time.
#include "exm1.h"
float original[2048];
uint8_t encoded[1031];
float decoded[2048];

uint32_t probe(uint32_t channels) {
    if (channels != 1 && channels != 2) return 1;
    uint32_t size = channels == 1 ? 516 : 1031;
    uint32_t state, status;
    if (laser_game_music_encode((LaserSliceF32){original, 1024 * channels},
            (LaserMutSliceU8){encoded, size}, channels, 65535, &state)) return 2;
    if (state == UINT32_MAX) return 3;
    if (laser_game_music_decode((LaserSliceU8){encoded, size},
            (LaserMutSliceF32){decoded, 2048}, channels, 1024, &status)) return 4;
    return status;
}
