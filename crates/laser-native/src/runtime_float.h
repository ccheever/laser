#include <math.h>
#pragma STDC FP_CONTRACT OFF

static double lsr_float_bits(uint64_t bits) {
    double v;
    memcpy(&v, &bits, sizeof v);
    return v;
}
/* @ref LLP 0001.002#6-numeric-semantics — shortest round trip, rendered
 * in decimal as Pilot's Rust Display does, including signed zero. */
static lsr_buf lsr_float_text(double v) {
    if (isnan(v)) return lsr_buf_lit("NaN", 3);
    if (isinf(v)) return signbit(v) ? lsr_buf_lit("-inf", 4) : lsr_buf_lit("inf", 3);
    /* @ref LLP 0007#q3-parser-native-performance--2026-10-23 — exact integers below 2^53 have a unique integer spelling */
    if (v >= -9007199254740991.0 && v <= 9007199254740991.0 && v == (double)(int64_t)v) {
        if (v == 0 && signbit(v)) return lsr_buf_lit("-0", 2);
        return lsr_signed_text((int64_t)v);
    }
    /* Every binary64 has a terminating decimal expansion with fewer than
     * 1100 significant digits. Round that exact expansion ourselves: Rust's
     * shortest formatter breaks decimal ties away from zero, unlike printf.
     * Trying the other neighbor also handles asymmetric rounding intervals
     * at powers of two. No floating arithmetic perturbs the input. */
    char exact[1120], text[40];
    snprintf(exact, sizeof exact, "%.1100e", fabs(v));
    int exp = atoi(strchr(exact, 'e') + 1);
    char significant[1102];
    significant[0] = exact[0];
    memcpy(significant + 1, exact + 2, 1100);
    for (int count = 1; count <= 17; count++) {
        uint64_t floor = 0;
        for (int i = 0; i < count; i++) floor = floor * 10 + (uint64_t)(significant[i] - '0');
        bool up = significant[count] >= '5';
        for (int neighbor = 0; neighbor < 2; neighbor++) {
            uint64_t coefficient = floor + (uint64_t)(neighbor ? !up : up);
            snprintf(text, sizeof text, "%s%llue%d", signbit(v) ? "-" : "",
                     (unsigned long long)coefficient, exp - count + 1);
            if (strtod(text, NULL) == v) goto found;
        }
    }
found:;
    const char *p = text;
    char out[768];
    size_t n = 0;
    if (*p == '-') { out[n++] = *p++; }
    const char *exponent = strchr(p, 'e');
    int point = atoi(exponent + 1);
    char digits[20];
    int len = 0;
    for (; p < exponent; p++) if (*p != '.') digits[len++] = *p;
    point += len;
    while (len > 1 && digits[len - 1] == '0') len--;
    if (point <= 0) {
        out[n++] = '0'; out[n++] = '.';
        for (int i = 0; i < -point; i++) out[n++] = '0';
        memcpy(out + n, digits, (size_t)len); n += (size_t)len;
    } else {
        for (int i = 0; i < point || i < len; i++) {
            if (i == point) out[n++] = '.';
            out[n++] = i < len ? digits[i] : '0';
        }
    }
    return lsr_buf_lit(out, n);
}
