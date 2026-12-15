// The native owner ABI exposes scalars only. Reborrow the three disjoint
// arenas between owner calls. Their layout and lifetime come from K.
#include "backing.c.generated"
#define JOIN0(a,b) a##b
#define JOIN(a,b) JOIN0(a,b)
#define OWNER(suffix) JOIN(OWNER_PREFIX,suffix)
#define API(suffix) JOIN(CRATE_PREFIX,suffix)
typedef OWNER(_State) State;

State *API(_create)(void) {
    State *state = calloc(1, OWNER(_size)(1));
    if (!state) return NULL;
    OWNER(_begin)(state, 1);
    if (OWNER(_create)(state, 0) != 0) { free(state); return NULL; }
    return state;
}
void API(_drop)(State *state) {
    OWNER(_clear)(state);
    free(state);
}
bool API(_reserve)(State *state, const uint32_t *sizes) {
    return OWNER(_method0)(state, 0, sizes[0], sizes[1], sizes[2]) == 1;
}
void *API(_view)(State *state, uint32_t index, uint32_t *length) {
    OWNER(_Slot) *slot = &state->slots[0];
    LaserArena *arena = index == 0 ? &slot->f0 : index == 1 ? &slot->f1 : &slot->f2;
    *length = arena->len;
    return laser_arena_buf(arena);
}
