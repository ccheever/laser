def flag(v):
    return str(bool(v)).lower()


def case(name, body):
    return f'@export_abi\npub fn test_at_sources_{name}() -> bool:\n' + ''.join(
        '\t'+s+'\n' for s in body)


def tests(rows):
    for n,line in enumerate(rows):
        key,*args=line.split()
        if key=='scene':
            flags,index=map(int,args)
            names='scene_admission vectors native_hints typography images tier2_text'.split()
            inputs=', '.join(f'{x}: {flag(flags & (1<<i))}' for i,x in enumerate(names))
            yield case(f'scene_{n}',[f'return at_scene_headers({inputs})=={index}'])
        else:
            raise ValueError(key)
