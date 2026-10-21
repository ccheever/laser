#include "cpu.hpp"
#include <algorithm>

void reference(const uint32_t* input, uint32_t* output, uint32_t w, uint32_t h) {
    const unsigned gains[] = {282, 256, 230, 256};
    const unsigned biases[] = {768, 1280, 1792, 0};
    const unsigned bg[] = {17, 43, 91};
    for (uint32_t y = 0; y < h; ++y) {
        for (uint32_t x = 0; x < w; ++x) {
            unsigned channels[4] = {};
            for (unsigned dy = 0; dy < 2; ++dy)
                for (unsigned dx = 0; dx < 2; ++dx) {
                    uint32_t pixel = input[(2*y+dy)*2*w + 2*x+dx];
                    for (unsigned c = 0; c < 4; ++c)
                        channels[c] += (pixel >> (8*c)) & 255;
                }
            for (unsigned c = 0; c < 4; ++c) channels[c] = (channels[c]+2)/4;
            uint32_t result = 0xff000000;
            for (unsigned c = 0; c < 3; ++c) {
                unsigned color = std::min(255u, (channels[c]*gains[c]+biases[c])/256);
                unsigned value = (color*channels[3]+bg[c]*(255-channels[3])+127)/255;
                result |= value << (8*c);
            }
            output[y*w+x] = result;
        }
    }
}

static inline uint32_t average(uint32_t a, uint32_t b, uint32_t c, uint32_t d, unsigned s) {
    return (((a>>s)&255)+((b>>s)&255)+((c>>s)&255)+((d>>s)&255)+2)>>2;
}

void fused_rows(const uint32_t* __restrict input, uint32_t* __restrict output,
                uint32_t w, uint32_t begin, uint32_t end) {
    for (uint32_t y = begin; y < end; ++y) {
        const uint32_t* top = input+4*y*w;
        const uint32_t* bottom = top+2*w;
        uint32_t* dst = output+y*w;
        for (uint32_t x = 0; x < w; ++x) {
            uint32_t a = top[2*x], b = top[2*x+1], c = bottom[2*x], d = bottom[2*x+1];
            uint32_t alpha = average(a,b,c,d,24);
            uint32_t r = std::min(255u, (average(a,b,c,d,0)*282+768)>>8);
            uint32_t g = std::min(255u, (average(a,b,c,d,8)*256+1280)>>8);
            uint32_t bl = std::min(255u, (average(a,b,c,d,16)*230+1792)>>8);
            r = (r*alpha+17*(255-alpha)+127)/255;
            g = (g*alpha+43*(255-alpha)+127)/255;
            bl = (bl*alpha+91*(255-alpha)+127)/255;
            dst[x] = r | (g<<8) | (bl<<16) | 0xff000000u;
        }
    }
}

// @ref LLP 0001.013#24-keep-numerical-contracts-explicit — the same fixed operation tree on CPU and device
float ordered_sum(const std::vector<float>& values) {
    float result = 0;
    for (float v : values) result = result + v;
    return result;
}

float tree_sum(std::vector<float> values) {
    if (values.empty()) return 0;
    do {
        std::vector<float> next((values.size()+255)/256);
        for (size_t g = 0; g < next.size(); ++g) {
            float scratch[256] = {};
            for (size_t i = 0; i < 256 && g*256+i < values.size(); ++i)
                scratch[i] = values[g*256+i];
            for (size_t s = 128; s > 0; s /= 2)
                for (size_t i = 0; i < s; ++i) scratch[i] = scratch[i] + scratch[i+s];
            next[g] = scratch[0];
        }
        values = std::move(next);
    } while (values.size() > 1);
    return values[0];
}
