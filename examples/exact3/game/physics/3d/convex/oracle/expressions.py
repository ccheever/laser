"""Read private expressions directly from the pinned modules for decision probes."""
def inspect(path, template):
    source=path.read_text()
    def expression(prefix, suffix=" {"):
        i=source.index(prefix)+len(prefix)
        return source[i:source.index(suffix,i)]
    if path.stem=="poly":
        short=expression("if l <= ")
        assert short==expression("if axis.length_squared() <= ")
        pieces=dict(SHORT="l <= "+short,DIRECTIONS="[axis, "+expression("for v in [axis, "),
                    SEPARATING="let separating = "+expression("let separating = ",";")+";",
                    SCORE="let edge_score = "+expression("let edge_score = ",";")+";")
    else:
        pieces=dict(BETTER="separation > "+expression("if separation > "),
                    SEEN="simplex.v[..simplex.count]"+expression("if simplex.v[..simplex.count]"))
    for name,value in pieces.items():
        template=template.replace("@"+name+"@",value)
    assert "@" not in template
    return template
