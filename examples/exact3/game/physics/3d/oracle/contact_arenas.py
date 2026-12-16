"""Specialize the K contact kernels for arena loans without copying physics.

K currently has no Arena[u32] -> Slice[u32] borrow. Keep the slice ABI for
small-buffer and refusal tests. Generate the arena instantiation from the
same K functions, with explicit prefix lengths in the two bounded reads.
No Rust source or observed result participates in the build.
"""
import re

def contact_arenas(code,terrain):
    loans={
        "convex_vec":"s","convex_store":"dst","clip_plane":"src dst",
        "convex_hit":"s","convex_write":"dst","convex_quad":"s",
        "convex_unique":"rows","convex_choose":"rows","reduce_count":"rows",
        "geo_add_hit":"hits"
    }
    kernels="clip_faces sat_preferring convex_contact contact geo_poly_step mesh_contact"
    if terrain:
        kernels+=" source_poly source_contact"
    for name in kernels.split():
        loans[name]="poly buffer hits"
    rename={"p3_"+key:"p3_arena_"+key for key in loans}
    result=[]
    for name,params in loans.items():
        pattern=r"(?m)^(?:pub )?fn p3_"+name+r"\([^\n]+\n(?:\t[^\n]*\n|\n)*"
        kernel,=re.findall(pattern,code)
        kernel=kernel.removeprefix("pub ")
        for param in params.split():
            old=param+": Slice[u32]"
            assert kernel.count(old)==1,(name,param)
            kernel=kernel.replace(old,param+": Arena[u32]")
        # A row of the sealed input is always a slice. Only temporary point
        # and witness reads change their indexing operation.
        if name in ("convex_vec","convex_hit"):
            kernel=re.sub(r'\bs\[([^\]]+)\]',r's.at(\1)',kernel)
        kernel=kernel.replace("=buffer[k]","=buffer.at(k)")
        if name=="clip_plane":
            kernel=kernel.replace("src: Arena[u32],","src: Arena[u32], words: u32,").replace("src.len","words")
        if name=="convex_quad":
            kernel=kernel.replace("s: Arena[u32],","s: Arena[u32], words: u32,").replace("s.len","words")
        kernel=re.sub(r'src: poly.take\((3\*\w+)\)',r'src: poly, words: \1',kernel)
        kernel=kernel.replace("s: rows.take(8*size)","s: rows, words: 8*size")
        kernel=re.sub(r'\bp3_\w+(?=\()',lambda m:rename.get(m[0],m[0]),kernel)
        result.append(kernel)
    return "\n".join(result)
