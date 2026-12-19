// @ref LLP 0049.017.011#restoring-room-after-a-pop
// Same sizes, alignments, split and repetitions as the original generator.
// Fill the destination exactly on the first visit. Every second visit
// starts with no slack and at least two successful removals.
static Task tight_task(U size,U family,U seed,U phase) {
    U n=((U[]){17,257,4096})[size], cut=n/3;
    U stack[4096], k=0, total=0;
    U *p=src+phase%8, *d=dst+(phase/8)%8;
    Task t={{{p,cut},{p+cut,n-cut}},{d,cut},{0,0},{0,0},n,((U[]){3072,256,16})[size]};
    for(U i=0;i<n;i++) {
        seed=1664525*seed+1013904223;
        if(i<cut) d[i]=seed;
        U x=seed;
        if(i>=cut) {
            U j=i-cut;
            // Empty and refill, repeated single-write cancellations,
            // a bounded random walk, or repeated two-pop/two-push cycles.
            int pop=j<2;
            if(family==0) pop=j<cut;
            if(family==1) pop=pop || (j&1);
            if(family==2) pop=pop || k==cut || (k && (seed>>28)<8);
            if(family==3) pop=(j%4)<2;
            if(pop) { assert(k); x=stack[k-1]; }
            else if(k && x==stack[k-1]) x^=1;
        }
        p[i]=x;
        if(k && stack[k-1]==x) { --k; total-=1+(x&255); }
        else if(k<cut) { stack[k++]=x; total+=1+(x&255); }
        else {
            assert(family==0 && i==3*cut);
            t.expected[1]=((W)(i-cut)<<32)|k;
            t.fare[1]=total;
            break;
        }
        if(i+1==cut || i+1==n) {
            U part=i+1==n;
            assert(part || k==cut);
            t.expected[part]=((W)(part?n-cut:cut)<<32)|k;
            t.fare[part]=total;
        }
    }
    return t;
}
