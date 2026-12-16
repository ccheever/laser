"""Choose committed K transcripts from the dialogues the adapter logged while
the exact-model tests (with their 48 seeded faults) drove the K explorer.

One transcript per issue code (the smallest), and the smallest passing
replay and exhaustive run per fixture. Random walks are left out for size;
test_explore_random keeps one. Every answer in a transcript is the Rust
subject's reply, and the final words are K's verdict under the Rust model."""
def issue(w):
    n=w[4]; i=5+6*n
    while True:
        if w[i]==0: return w[i+4]
        k=w[i+2]; i+=3+6*k; ln=w[i]; i+=1+ln
def encode(v):
    out=[]
    for n in v:
        while n>=128:
            out.append('\\x%02x'%((n&127)|128)); n>>=7
        out.append('\\x%02x'%n)
    return ''.join(out)
def select(text):
    lines=sorted({l for l in text.split('\n') if l},key=lambda l:(len(l.split()),l))
    pick={}
    for l in lines:
        w=list(map(int,l.split()))
        code=issue(w)
        key=('issue',code) if code else ('pass',w[0],w[1])
        if key[0]=='pass' and key[1]==2: continue
        if key not in pick: pick[key]=w
    chosen=sorted(pick.values(),key=lambda w:(len(w),w))
    return ''.join(f'pub fn test_explore_t{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn explore_transcript(b"{encode(w)}")\n'
                   for i,w in enumerate(chosen))
