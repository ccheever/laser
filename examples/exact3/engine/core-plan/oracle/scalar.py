def replay(data):
    lines = []
    for row in data.splitlines():
        kind,*a = row.split()
        if kind == 'trace': continue
        if kind == 'valid':
            n,h,p = a
            lines.append(f'cp_index_height_status(f64_from_bits({n}))=={h} and cp_index_port_status(f64_from_bits({n}))=={p}')
        elif kind == 'split':
            lo,hi,l,r,x = a
            lines.append(f'f64_to_bits(cp_index_split(before: f64_from_bits({lo}), after: f64_from_bits({hi}), left: f64_from_bits({l}), right: f64_from_bits({r})))=={x}')
        elif kind == 'token':
            epoch,generation,ok=a
            lines.append(f'cp_index_token_matches(epoch: 1, generation: 1, sent_epoch: {epoch}, sent_generation: {generation})=={["false","true"][int(ok)]}')
        elif kind == 'edge':
            n,_,_,_,mid,hi,_,_=a
            lines.append(f'f64_to_bits(cp_index_split(before: 0.0, after: f64_from_bits({hi}), left: f64_from_bits({n}), right: f64_from_bits({n})))=={mid}')
        else:
            raise ValueError(row)
    body = '\npub fn test_cp_units() -> bool:\n\tfacets no_gc\n'
    body += ''.join(f'\tif not ({s}): return false\n' for s in lines)
    return body+'\treturn true\n',len(lines)
