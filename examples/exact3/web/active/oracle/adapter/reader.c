/* One instance supplies the three loans. No heap pointers escape the module. */
static uint8_t input_bytes[16384], output_bytes[131072];
/* 16 MiB per instance. md_flatten needs additional piece and text
 * storage beyond the initial md_init layout, even on blank lines. */
static uint32_t scratch_words[4194304], input_len;
static int64_t parsed;
__attribute__((export_name("prepare")))
uint32_t reader_prepare(uint32_t n) {
    int64_t result;
    if (laser_web_active_reader_prepare(input_len, n,
        (LaserMutSliceU8){input_bytes, sizeof input_bytes}, &result) || result < 0) return 0;
    input_len = (uint32_t)result;
    return (uint32_t)input_bytes;
}
__attribute__((export_name("parse")))
uint32_t reader_parse(void) {
    if (laser_web_active_reader_parse((LaserSliceU8){input_bytes, input_len},
        (LaserMutSliceU32){scratch_words, sizeof scratch_words / sizeof *scratch_words},
        (LaserMutSliceU8){output_bytes, sizeof output_bytes}, &parsed)) parsed = -1;
    return parsed < 0 ? 0 : (uint32_t)output_bytes;
}
__attribute__((export_name("size")))
uint32_t reader_size(void) {
    uint32_t n;
    return laser_web_active_reader_size(parsed, &n) ? 0 : n;
}
