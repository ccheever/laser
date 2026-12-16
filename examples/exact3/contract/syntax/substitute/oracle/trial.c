#include "abi/trial.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char **argv) {
    char *line = NULL;
    size_t cap = 0;
    unsigned count = 0;
    bool guard = false;
    if (laser_test_cs_su_capacity(&guard) || !guard) return 1;
    if (laser_test_cs_su_free_miss(&guard) || !guard) return 1;
    if (laser_test_cs_su_resolve_stack(&guard) || !guard) return 1;
    if (laser_test_cs_su_lifted_dispatch(&guard) || !guard) return 1;
    while (getline(&line,&cap,stdin)>0) {
        char *start = line;
        uint32_t expected = 0, answer = 0;
        if (argc == 1) {
            expected = strtoul(line, &start, 10);
            if (*start++ != '|') return 2;
        }
        unsigned n = strcspn(start,"\r\n");
        if (n%2) return 2;
        for (unsigned i=0; i<n/2; ++i) {
            char pair[] = {start[2*i], start[2*i+1], 0};
            start[i] = strtoul(pair,NULL,16);
        }
        LaserSliceU8 bytes = {(uint8_t *)start,n/2};
        if (argc==1) {
            if (laser_cs_su_shown(bytes,&answer) || answer!=expected) return 1;
        } else {
            bool ok = false;
            if (laser_cs_su_replay(bytes,&ok) || !ok) return 1;
        }
        ++count;
    }
    free(line);
    return !count;
}
