#include "api.h"
int main(void) {
    Cell c = {0};
    c.kind = 7;
    c.span.from = 123;
    c.value = 0x123456789abcdef0ULL;
    return cell_value(&c) != (c.value ^ c.span.from ^ c.kind);
}
