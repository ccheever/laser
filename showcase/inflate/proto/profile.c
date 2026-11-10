/* Test driver: sample one parity cell after preparing each message's exact
 * incoming state. Snapshot restore and output verification are outside decode. */
#include "inflate_msg.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef struct {
    uint8_t *wire, *plain, *out;
    size_t n, m;
    char cell[64];
    GatewayState before;
} Item;
static void fail(const char *s) { fprintf(stderr,"%s\n",s); exit(1); }
static uint8_t *read_file(const char *root, const char *name, size_t *n) {
    char path[4096]; snprintf(path,sizeof path,"%s/%s",root,name);
    FILE *f = fopen(path,"rb"); if (!f) fail(path);
    fseek(f,0,SEEK_END); *n = ftell(f); rewind(f);
    uint8_t *p = malloc(*n+1); if (!p) fail("alloc");
    if (fread(p,1,*n,f) != *n) fail("read"); fclose(f); return p;
}
int main(int argc, char **argv) {
    if (argc != 4) fail("profile ROOT plan-with-cell.tsv cell");
    FILE *f = fopen(argv[2],"r"); if (!f) fail("plan");
    Item *items = calloc(64,sizeof *items); unsigned count = 0;
    char wire[1024], plain[1024], cell[64], connection[64], previous[64] = "";
    GatewayState state; uint32_t tables[GATEWAY_TABLE_BYTES/4];
    laser_gateway_reset(&state);
    while (fscanf(f,"%1023s %1023s %63s %63s",wire,plain,cell,connection) == 4) {
        if (count == 64) fail("count");
        if (strcmp(connection,previous)) { laser_gateway_reset(&state); strcpy(previous,connection); }
        Item *m = &items[count++];
        m->wire = read_file(argv[1],wire,&m->n); m->plain = read_file(argv[1],plain,&m->m);
        m->out = malloc(m->m+1); strcpy(m->cell,cell); m->before = state;
        int64_t made = laser_gateway_message(&state,m->wire,m->n,m->out,m->m+1,tables,sizeof tables);
        if (made != (int64_t)m->m || memcmp(m->out,m->plain,m->m)) fail("precheck");
    }
    fclose(f);
    uint64_t stop = clock_gettime_nsec_np(CLOCK_UPTIME_RAW)+UINT64_C(5000000000);
    unsigned iterations = 0;
    while (clock_gettime_nsec_np(CLOCK_UPTIME_RAW) < stop) {
        for (unsigned repeat = 0; repeat < 64; repeat++) {
            for (unsigned i = 0; i < count; i++) {
                Item *m = &items[i]; if (strcmp(m->cell,argv[3])) continue;
                state = m->before;
                int64_t made = laser_gateway_message(&state,m->wire,m->n,m->out,m->m+1,tables,sizeof tables);
                if (made != (int64_t)m->m) fail("decode");
            }
        }
        iterations++;
    }
    for (unsigned i = 0; i < count; i++) {
        if (!strcmp(items[i].cell,argv[3]) && memcmp(items[i].out,items[i].plain,items[i].m)) fail("postcheck");
    }
    printf("%u batches complete\n",iterations);
    return 0;
}
