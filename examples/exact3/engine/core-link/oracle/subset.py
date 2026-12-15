"""For kmutate, compile only the functions reached by this group's tests."""
import re
def subset(src,tests):
    functions=re.compile(r'^(?:@export_abi\n)?(?:pub )?fn (\w+)\([^\n]*\n(?:\t[^\n]*\n|\n)*',re.M)
    bodies={m[1]:m[0] for m in functions.finditer(src)}
    names=re.compile(r'\b(\w+)\(')
    todo=set(names.findall(tests))
    used=set()
    while todo:
        key=todo.pop()
        if key in used or key not in bodies: continue
        used.add(key)
        todo.update(names.findall(bodies[key]))
    return functions.sub(lambda m:m[0] if m[1] in used else '',src)
