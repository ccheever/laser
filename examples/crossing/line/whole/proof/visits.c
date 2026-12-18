// @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
// Link the four concrete examples with the independently built controls.
// Only the Lean model checks store order. This checks the observable ABI.
#include "api.h"
ENTRY(spec);
static void sample(Fit *fit, U used, U capacity, U scale, U limit,
                   int poison, U count, U width) {
    U input[48], before[48], line[54], want[54];
    for (U i = 0; i < 48; ++i) {
        input[i] = before[i] = poison && i == 47 ? UINT32_MAX : (i + 1) * scale;
    }
    for (U i = 0; i < 54; ++i) line[i] = 7777;
    if (used) {
        line[1] = 3;
        if (capacity >= 2) line[2] = 7;
    }
    memcpy(want, line, sizeof line);
    // Independent sequential addition. Refuse a wrapped sum.
    W sum = used ? 7 : 0;
    U end = used;
    if (used <= capacity) {
        for (U i = 0; i < 48 && end < capacity; ++i) {
            W next = sum + before[i];
            if (next > limit) break;
            want[1 + end++] = (U)(sum = next);
        }
        assert(end == count && sum == width);
    } else {
        assert(count == UINT32_MAX && width == UINT32_MAX);
    }
    W out = ((W)888 << 32) | 777;
    U rc = fit((Read){input,48}, (Edit){line + 1,capacity}, used, limit, &out);
    assert(!rc && (U)out == width && (out >> 32) == count);
    assert(!memcmp(input, before, sizeof input));
    assert(!memcmp(line, want, sizeof line));
}

static void cases(const Arm *a) {
    sample(a->fit, 0, 48, 1, 1176, 0, 48, 1176);
    sample(a->fit, 0, 48, 0x234567, 0xa206d128, 0, 48, 0xa206d128);
    sample(a->fit, 2, 52, 1, 1176, 1, 49, 1135);
    sample(a->fit, 2, 1, 1, 1176, 0, UINT32_MAX, UINT32_MAX);
    printf("%s passed four cases\n", a->name);
}
int main(void) {
    live();
    const Arm portable = ARM(spec);
    cases(&portable);
    for (size_t i = 0; i < sizeof arms / sizeof *arms; ++i) cases(&arms[i]);
    return 0;
}
