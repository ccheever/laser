// Supplemental experiment only. Both private bodies and the Rust row
// obey the platform ABI on these registers. Each call receives exactly
// two rows of 2*cols words and a disjoint output of cols words.
typedef U Row(const U *, const U *, U *, U, U);
extern Row four, eight, paired;
extern Build sliced_make;

__attribute__((always_inline))
static inline U traverse(U w,U h,Read src,Write dst,U *ok,Row *row,U group) {
    Wide n = (Wide)w*h;
    *ok = w && h && !((w|h)&15) && n==src.len && n/256*85==dst.len;
    if (!*ok) return 0;
    const U *in = src.ptr;
    U *out = dst.ptr;
    for (U level=1; level<=4; ++level) {
        const U *first=out;
        U cols=w/2;
        for (U y=0; y<h; y+=2) {
            if (row(in,in+w,out,cols,cols/group)!=1) return 1;
            in+=2*w;
            out+=cols;
        }
        in=first;
        w/=2;
        h/=2;
    }
    return 0;
}

U four_make(U w,U h,Read src,Write dst,U *ok) {
    return traverse(w,h,src,dst,ok,four,4);
}
U eight_make(U w,U h,Read src,Write dst,U *ok) {
    return traverse(w,h,src,dst,ok,eight,8);
}
U paired_make(U w,U h,Read src,Write dst,U *ok) {
    return traverse(w,h,src,dst,ok,paired,4);
}
