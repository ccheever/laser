/*
 * Target D (`LLP 0033`): Ben Dicken (`bddicken/languages`) Levenshtein Benchmark Runner
 * for Laser v2 (`levenshtein_myers` + `levenshtein_wf`).
 *
 * Supports BOTH official `bddicken/languages` protocols:
 *   1. Modern in-process kernel runner (`./run <run_ms> <warmup_ms> <input_file>`)
 *      Output: `mean_ms,std_dev_ms,min_ms,max_ms,runs,result` (expected checksum `554324`).
 *   2. Legacy whole-process CLI runner (`./code <word1> <word2> ...`)
 *      Output: `times: 7656\nmin_distance: 7\n`.
 *
 * Build with `-DLASER_LEV_MODE_WF` for strict classic 4-row tiled Wagner-Fischer, or default
 * for bit-parallel Myers Wagner-Fischer (with optional Two-TU AVX2 runtime CPUID dispatch
 * when `-DLASER_LEV_TWO_TU_AVX2` is enabled!).
 */
#define _POSIX_C_SOURCE 200809L

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#include "levenshtein_myers.h"
#include "levenshtein_wf.h"

#ifdef LASER_LEV_TWO_TU_AVX2
extern uint32_t laser_avx2_levenshtein_distance(LaserSliceU8 a, LaserSliceU8 b, uint32_t *out_ret);
typedef uint32_t (*LevFn)(LaserSliceU8, LaserSliceU8, uint32_t *);
static LevFn select_lev_fn(void) {
#if defined(__x86_64__) && (defined(__GNUC__) || defined(__clang__))
    if (__builtin_cpu_supports("avx2")) {
        return laser_avx2_levenshtein_distance;
    }
#endif
    return laser_levenshtein_distance;
}
#endif

static int64_t now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t)ts.tv_sec * INT64_C(1000000000) + (int64_t)ts.tv_nsec;
}

static char **read_lines(const char *filename, int *out_count) {
    FILE *f = fopen(filename, "r");
    if (!f) {
        fprintf(stderr, "Could not open file: %s\n", filename);
        exit(1);
    }
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    char *buf = (char *)malloc((size_t)sz + 1u);
    if (!buf || fread(buf, 1, (size_t)sz, f) != (size_t)sz) {
        fprintf(stderr, "Failed reading file: %s\n", filename);
        exit(1);
    }
    buf[sz] = '\0';
    fclose(f);

    int cap = 128;
    int count = 0;
    char **words = (char **)malloc((size_t)cap * sizeof(char *));
    for (char *tok = strtok(buf, "\n"); tok != NULL; tok = strtok(NULL, "\n")) {
        size_t len = strlen(tok);
        while (len > 0u && tok[len - 1u] == '\r') {
            tok[--len] = '\0';
        }
        if (count == cap) {
            cap *= 2;
            words = (char **)realloc(words, (size_t)cap * sizeof(char *));
        }
        words[count++] = strdup(tok);
    }
    free(buf);
    *out_count = count;
    return words;
}

typedef struct {
    uint32_t *distances;
    int       count;
} DistancesResult;

static DistancesResult run_distances(const LaserSliceU8 *words, int n
#ifdef LASER_LEV_TWO_TU_AVX2
    , LevFn lev_fn
#endif
) {
    int pairs = (n * (n - 1)) / 2;
    uint32_t *dists = (uint32_t *)malloc((size_t)pairs * sizeof(uint32_t));
    int idx = 0;
    for (int i = 0; i < n; i++) {
        for (int j = i + 1; j < n; j++) {
            uint32_t d = 0u;
#ifdef LASER_LEV_MODE_WF
            (void)laser_levenshtein_wf(words[i], words[j], &d);
#elif defined(LASER_LEV_TWO_TU_AVX2)
            (void)lev_fn(words[i], words[j], &d);
#else
            (void)laser_levenshtein_distance(words[i], words[j], &d);
#endif
            dists[idx++] = d;
        }
    }
    DistancesResult r = { dists, pairs };
    return r;
}

int main(int argc, char **argv) {
#ifdef LASER_LEV_TWO_TU_AVX2
    LevFn lev_fn = select_lev_fn();
#endif

#ifndef LASER_LEV_LEGACY
    if (argc != 4) {
        fprintf(stderr, "Usage: %s <run_ms> <warmup_ms> <input_file>\n", argv[0]);
        return 1;
    }
    int run_ms = atoi(argv[1]);
    int warmup_ms = atoi(argv[2]);
    int wc = 0;
    char **raw = read_lines(argv[3], &wc);
    LaserSliceU8 *slices = (LaserSliceU8 *)malloc((size_t)wc * sizeof(LaserSliceU8));
    for (int i = 0; i < wc; i++) {
        slices[i].ptr = (const uint8_t *)raw[i];
        slices[i].len = (uint32_t)strlen(raw[i]);
    }

    /* Warmup */
    if (warmup_ms > 0) {
        int64_t w_limit = (int64_t)warmup_ms * INT64_C(1000000);
        int64_t w_elapsed = 0;
        while (w_elapsed < w_limit) {
            int64_t t0 = now_ns();
            DistancesResult r = run_distances(slices, wc
#ifdef LASER_LEV_TWO_TU_AVX2
                , lev_fn
#endif
            );
            w_elapsed += now_ns() - t0;
            free(r.distances);
        }
    }

    /* Timed runs (matches bddicken/languages lib/c/benchmark.c semantics) */
    int cap = 1024;
    int runs = 0;
    double *samples_ms = (double *)malloc((size_t)cap * sizeof(double));
    int64_t limit_ns = (int64_t)run_ms * INT64_C(1000000);
    int64_t total_ns = 0;
    DistancesResult last = { NULL, 0 };

    while (1) {
        int64_t t0 = now_ns();
        DistancesResult r = run_distances(slices, wc
#ifdef LASER_LEV_TWO_TU_AVX2
            , lev_fn
#endif
        );
        int64_t dt = now_ns() - t0;
        free(last.distances);
        last = r;
        if (runs == cap) {
            cap *= 2;
            samples_ms = (double *)realloc(samples_ms, (size_t)cap * sizeof(double));
        }
        samples_ms[runs++] = (double)dt / 1e6;
        total_ns += dt;
        if (total_ns >= limit_ns) {
            break;
        }
    }

    /* Sum distances outside the timed region */
    int64_t sum = 0;
    for (int i = 0; i < last.count; i++) {
        sum += (int64_t)last.distances[i];
    }

    double sum_ms = 0.0, min_ms = samples_ms[0], max_ms = samples_ms[0];
    for (int i = 0; i < runs; i++) {
        sum_ms += samples_ms[i];
        if (samples_ms[i] < min_ms) min_ms = samples_ms[i];
        if (samples_ms[i] > max_ms) max_ms = samples_ms[i];
    }
    double mean_ms = sum_ms / (double)runs;
    double var = 0.0;
    for (int i = 0; i < runs; i++) {
        double d = samples_ms[i] - mean_ms;
        var += d * d;
    }
    double std_dev_ms = runs > 1 ? sqrt(var / (double)(runs - 1)) : 0.0;
    printf("%.6f,%.6f,%.6f,%.6f,%d,%ld\n",
           mean_ms, std_dev_ms, min_ms, max_ms, runs, (long)sum);

    free(samples_ms);
    free(last.distances);
    for (int i = 0; i < wc; i++) free(raw[i]);
    free(raw);
    free(slices);
    return 0;
#else
    if (argc < 3) {
        fprintf(stderr, "Please provide at least two strings as arguments.\n");
        return 1;
    }
    int n = argc - 1;
    LaserSliceU8 stack_slices[256];
    LaserSliceU8 *slices = n <= 256
        ? stack_slices
        : (LaserSliceU8 *)malloc((size_t)n * sizeof(LaserSliceU8));
    for (int i = 0; i < n; i++) {
        slices[i].ptr = (const uint8_t *)argv[i + 1];
        slices[i].len = (uint32_t)strlen(argv[i + 1]);
    }
    uint32_t min_d = UINT32_MAX;
    int times = 0;
    for (int i = 0; i < n; i++) {
        for (int j = 0; j < n; j++) {
            if (i == j) continue;
            uint32_t d = 0u;
#ifdef LASER_LEV_MODE_WF
            (void)laser_levenshtein_wf(slices[i], slices[j], &d);
#elif defined(LASER_LEV_TWO_TU_AVX2)
            (void)lev_fn(slices[i], slices[j], &d);
#else
            (void)laser_levenshtein_distance(slices[i], slices[j], &d);
#endif
            if (d < min_d) min_d = d;
            times++;
        }
    }
    printf("times: %d\nmin_distance: %u\n", times, min_d);
    if (slices != stack_slices) free(slices);
    return 0;
#endif
}
