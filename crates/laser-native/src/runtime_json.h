/* @ref LLP 0001.002#13-data-and-schemas — validate and preserve number
 * lexemes; printing keeps object order and duplicate names, as Pilot does. */
static void lsr_number_validate(lsr_buf *text) {
    uint64_t i = 0;
    const uint8_t *s = buf_data(text);
    uint64_t n = text->len;
    if (i < n && s[i] == '-') i++;
    if (i < n && s[i] == '0') i++;
    else if (i < n && s[i] >= '1' && s[i] <= '9') {
        while (i < n && s[i] >= '0' && s[i] <= '9') i++;
    } else goto bad;
    if (i < n && s[i] == '.') {
        uint64_t start = ++i;
        while (i < n && s[i] >= '0' && s[i] <= '9') i++;
        if (start == i) goto bad;
    }
    if (i < n && (s[i] == 'e' || s[i] == 'E')) {
        i++;
        if (i < n && (s[i] == '+' || s[i] == '-')) i++;
        uint64_t start = i;
        while (i < n && s[i] >= '0' && s[i] <= '9') i++;
        if (start == i) goto bad;
    }
    if (i == n) return;
bad:
    lsr_trap("E_TYPE_MISMATCH", "expected JSON number");
}
static double lsr_number_float(lsr_buf *text) {
    lsr_number_validate(text);
    char *s = lsr_cstr(text);
    double value = strtod(s, NULL);
    free(s);
    return value;
}
static void lsr_json_raw(lsr_buf *out, const char *text, uint64_t n) {
    append_buf(out, (const uint8_t *)text, n);
}
static void lsr_json_quote(lsr_buf *out, lsr_buf *text) {
    static const char hex[] = "0123456789abcdef";
    push_buf(out, '"');
    uint64_t start = 0;
    const uint8_t *data = buf_data(text);
    for (uint64_t i = 0; i < text->len; i++) {
        uint8_t c = data[i];
        if (c >= 32 && c != '"' && c != '\\') continue;
        append_buf(out, data + start, i - start);
        start = i + 1;
        switch (c) {
        case '"': lsr_json_raw(out, "\\\"", 2); break;
        case '\\': lsr_json_raw(out, "\\\\", 2); break;
        case '\b': lsr_json_raw(out, "\\b", 2); break;
        case '\f': lsr_json_raw(out, "\\f", 2); break;
        case '\n': lsr_json_raw(out, "\\n", 2); break;
        case '\r': lsr_json_raw(out, "\\r", 2); break;
        case '\t': lsr_json_raw(out, "\\t", 2); break;
        default:
            if (c < 32) {
                lsr_json_raw(out, "\\u00", 4);
                push_buf(out, hex[c >> 4]); push_buf(out, hex[c & 15]);
            }
        }
    }
    if (text->len > start) append_buf(out, data + start, text->len - start);
    push_buf(out, '"');
}
