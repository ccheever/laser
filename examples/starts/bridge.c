// K's public ABI returns status separately. Keep that cost in the call.
#include "k.h"
#include <stdlib.h>

typedef uint64_t word;
typedef uint32_t count;

static word done(count status, const word *out) {
    if (status != LASER_OK) abort();
    return *out;
}

word k_carry(const word *d, count dn, const word *u, count un,
             word *x, count xn, word *y, count yn) {
    word result;
    count status = laser_run((LaserSliceU64){d,dn}, (LaserSliceU64){u,un},
                             (LaserMutSliceU64){x,xn}, (LaserMutSliceU64){y,yn}, &result);
    return done(status, &result);
}

word k_unfold(word *x, count n) {
    word result;
    count status = laser_unfold((LaserMutSliceU64){x,n}, &result);
    return done(status, &result);
}

word k_compose(const word *s, count sn, word *x, count xn, word *y, count yn) {
    word result;
    count status = laser_compose((LaserSliceU64){s,sn}, (LaserMutSliceU64){x,xn},
                                 (LaserMutSliceU64){y,yn}, &result);
    return done(status, &result);
}

word k_solve(const count *g, count gn, const count *e, count en,
             const word *d, count dn, const word *u, count un,
             word *x, count xn, word *y, count yn, word limit) {
    word result;
    count status = laser_solve((LaserSliceU32){g,gn}, (LaserSliceU32){e,en},
                               (LaserSliceU64){d,dn}, (LaserSliceU64){u,un},
                               (LaserMutSliceU64){x,xn}, (LaserMutSliceU64){y,yn}, limit, &result);
    return done(status, &result);
}

word k_accumulate(const count *i, count n, const word *v, count m, word *b, count bn) {
    word result;
    count status = laser_accumulate((LaserSliceU32){i,n}, (LaserSliceU64){v,m},
                                    (LaserMutSliceU64){b,bn}, &result);
    return done(status, &result);
}

word k_split(word *x, count n, word cut) {
    word result;
    count status = laser_split((LaserMutSliceU64){x,n}, (count)cut, &result);
    return done(status, &result);
}

word k_partition(word *x, count n, word cut) {
    word result;
    count status = laser_partition((LaserMutSliceU64){x,n}, (count)cut, &result);
    return done(status, &result);
}
