"""Directed wire, scratch and failure precedence cases for the replay."""
from struct import pack


def word(x):
    return pack('<I',x)


def frame(data):
    return word(len(data))+data


def test(name, lines):
    print(f'pub fn test_gc_saves_{name}() -> bool:')
    for line in lines:
        print('\t'+line)
    print('\treturn true')


def input_limits(lit):
    z=word(0)
    one=word(1)
    def event(tag):
        return bytes(9)+word(tag)
    reserved=z+one+event(5)+frame(b'exact.dev/x')+z+z+z
    lines=['var scratch: FixedArray[u8, 64]=fixed_new()']
    for capsule,delivery,code in [(True,True,760),(True,False,761),(False,True,760),(False,False,0)]:
        lines.append(f'if gc_saves_input(src: {lit(reserved)}, tick: 0, version: 5, capsule: {str(capsule).lower()}, delivery: {str(delivery).lower()}, slots: false, edit scratch: scratch.as_mut_slice())!={code}: return false')
    test('reserved',lines)

    # at is the start of a suspected length. Exercise both kinds of
    # held name, presses, moves, and failures on the preceding entry.
    held=one+b'x'+one+frame(b'a')+one
    queue=z+one+event(0)+frame(b'a')
    presses=queue+one+b'x'
    contacts=presses+frame(b'a')+bytes(8)+one
    moves=contacts+bytes(6)+one
    cases=[
        (one+b'x'+one,5,True),(held,5,True),
        (held+frame(b'a')+b'x',5,False),
        (z+one+event(5),5,True),(z+one+event(4),5,False),
        (z+one+event(2),5,True),(z+one+event(0),5,True),
        (presses,5,True),(moves+event(1),5,True),
        (queue+one+event(0),3,True),
        (z+z+z+z,5,False),(queue+z,5,False),
        (one,5,False),(queue+one,5,False),
        (z+one+b'x',5,False),(contacts+b'x',5,False),
        (presses+frame(b'a')+b'x',5,False),
        (held+frame(b'a')+bytes(8)+one+event(2),5,True),
        (z+word(2)+event(0)+frame(b'a')+event(1),5,True),
    ]
    lines=[]
    for src,v,yes in cases:
        call=f'gc_saves_text_prefix(src: {lit(src+bytes(1))}, version: {v}, at: {len(src)}, slots: false)'
        lines.append('if '+('not ' if yes else '')+call+': return false')
    for data in [word(2)+bytes(9), z*4+word(9)]:
        lines.append(f'if gc_saves_text_prefix(src: {lit(data)}, version: 5, at: {len(data)}, slots: false): return false')
    test('text_prefixes',lines)
    lines=['var p=gc_saves_start(gc_saves_head(b""))','p.version=5']
    for i,(src,status,why,at) in enumerate([(presses+word(9),2,16,len(presses)),(word(1),2,2,0),(z+one+event(4)+word(9),2,2,21),(z+one+event(5)+word(9),2,16,21),(z+one+event(8),7,7,17)]):
        lines.append(f'let e{i}=gc_saves_input_error(p:, src: {lit(src)}, status: {status}, slots: false)')
        lines.append(f'if e{i}.code!=10 or e{i}.at!={at} or e{i}.why!={why}: return false')
    test('bad_prefixes',lines)


def parse_limits(lit):
    one=word(1)
    lines=['var p=gc_saves_start(gc_saves_head(b""))','p.code=0','var rows: FixedArray[u32, 9]=fixed_new()','var nodes: FixedArray[u64, 32]=fixed_new()']
    def resource(n):
        return pack('<QBQ',n,1,7)
    entries=word(3)+resource(1)+resource(2)+resource(1)
    for i,(src,scan,code,why,order) in enumerate([
        (one+bytes(8)+b'\xff',False,6,255,0),
        (one,False,4,3,0),(one+bytes(8),False,4,9,0),
        (entries,True,7,0,2),(entries,False,4,10,2),
        (word(2)+resource(1)+resource(1),False,7,0,1),
        (word(3)+resource(1)+resource(2)+resource(3),True,0,0,3),
    ]):
        lines.append(f'var r{i}=gd_reader()')
        lines.append(f'let q{i}=gc_saves_entries(src: {lit(src)}, resources: true, scan: {str(scan).lower()}, p:, edit r: r{i}, edit rows: rows.as_mut_slice(), edit nodes: nodes.as_mut_slice())')
        lines.append(f'if q{i}.code!={code} or q{i}.why!={why} or q{i}.order!={order}: return false')
    test('bounds',lines)
    lines=['let p=gc_saves_start(gc_saves_head(b""))','var rows: FixedArray[u32, 3]=fixed_new()']
    for i,(src,code,why,at) in enumerate([(word(2)+word(0)+word(9),4,2,8),(one,4,3,0),(one+b'x',3,0,5),(one+frame(b'\xff')+word(0),4,4,4),(one+word(9),4,2,4),(word(2)+frame(b'')+frame(b'')+frame(b''),9,0,16)]):
        lines.append(f'var r{i}=gd_reader()')
        lines.append(f'let c{i}=gc_saves_caps(src: {lit(src)}, p:, edit r: r{i}, edit rows: rows.as_mut_slice())')
        lines.append(f'if c{i}.code!={code} or c{i}.why!={why} or c{i}.at!={at}: return false')
    lines.append('var short=gd_reader()')
    lines.append(f'let ask=gc_saves_caps(src: {lit(one+word(0)+word(0))}, p:, edit r: short, edit rows: rows.as_mut_slice().take_mut(2))')
    lines.append('if ask.code!=12 or ask.detail!=1 or ask.at!=4: return false')
    test('cap_priority',lines)
    lines=['let p=gc_saves_start(gc_saves_head(b"EXACT3GS"))','var rows: FixedArray[u32, 12]=fixed_new()']
    for i,(names,expected) in enumerate([([b'ab',b'ac',b'a'],0),([b'ab',b'ac',b'a',b'ab'],9),([b'',b''],9)]):
        caps=word(len(names))+b''.join(frame(name)+frame(b'') for name in names)
        lines.append(f'var r{i}=gd_reader()')
        lines.append(f'let e{i}=gc_saves_caps(src: {lit(caps)}, p:, edit r: r{i}, edit rows: rows.as_mut_slice())')
        if expected:
            lines.append(f'if e{i}.code!=9 or e{i}.at!={len(caps)-4-len(names[-1])} or e{i}.why!={len(names[-1])}: return false')
        else:
            lines.append(f'if r{i}.code!=0 or e{i}.caps!={len(names)} or e{i}.code!=p.code: return false')
    test('cap_name_bytes',lines)
    # A bad length followed by EOF must retain its own error and offset.
    header=b'EXACT3GS'+word(5)+bytes(20)+bytes.fromhex('4d02ef25039e8114')+b'\0'+word(0)
    base=header+word(0)+bytes(24)
    sealed=header+one+resource(1)+bytes(20)
    lines=['var rows: FixedArray[u32, 3]=fixed_new()','var nodes: FixedArray[u64, 32]=fixed_new()']
    for i,src in enumerate([sealed,base,base+bytes(4),base+bytes(8)]):
        lines.append(f'let e{i}=gc_saves_parse(src: {lit(src+one)}, scan: false, edit rows: rows.as_mut_slice(), edit nodes: nodes.as_mut_slice())')
        lines.append(f'if e{i}.code!=4 or e{i}.why!=2 or e{i}.at!={len(src)}: return false')
    lines.append(f'let small=gc_saves_parse(src: {lit(base)}, scan: false, edit rows: rows.as_mut_slice(), edit nodes: nodes.as_mut_slice().take_mut(7))')
    lines.append('if small.code!=13: return false')
    test('section_priority',lines)


def write_limits(lit):
    lines=['var entries: FixedArray[u64, 3]=fixed_new()', 'var omit: FixedArray[u64, 1]=fixed_new()', 'var tags: FixedArray[u32, 1]=fixed_new()', 'var dst: FixedArray[u8, 160]=fixed_new()', 'entries[0]=42']
    for i,(columns,kind,omitted,values,want) in enumerate([(0,0,42,b'',0),(0,0,43,frame(b'x'),0),(1,0,42,frame(b'y'),0),(1,1,42,b'',2),(0,2,42,b'',2),(2,0,42,b'',2)]):
        lines.extend([f'omit[0]={omitted}',f'entries[1]={kind}'])
        lines.append(f'let w{i}=gc_saves_write(logic: 0, content: 0, hz: 1, tick: 0, seed: 1, args_shape: b"", args: b"", sealed: b"", allocator: b"", columns: {columns}, entries: entries.as_slice(), shapes: {lit(word(0))}, values: {lit(values)}, omit: omit.as_slice(), compress: false, content_bytes: false, migrating: false, input: b"", messages: b"", cues: b"", digest: 0, caps: b"", edit tags: tags.as_mut_slice(), edit dst: dst.as_mut_slice())')
        lines.append(f'if w{i}.status!={want}: return false')
        if want==0:
            # Writer::bool(false) for the omitted resource. The other id
            # and the column with the same id must keep their own byte.
            byte=(0,ord('x'),ord('y'))[i]
            lines.append(f'if w{i}.length!=110 or dst.as_slice().read_u32_le(81)!=1 or dst[85]!={byte}: return false')
    test('omitted_resource',lines)
    lines=['var dst: FixedArray[u8, 16]=fixed_new()']
    for flag,n in [('true',13),('false',4)]:
        lines.append(f'let c{n}=gc_saves_capabilities(caps: {lit(frame(b"x")+frame(b""))}, retain_empty: {flag}, pos: 0, edit dst: dst.as_mut_slice())')
        lines.append(f'if c{n}.status!=0 or c{n}.length!={n}: return false')
    lines+=['var raw: FixedArray[u8, 512]=fixed_new()','if gc_saves_write_section(src: raw.as_slice(), compress: true, tag: 0, pos: 13, edit dst: dst.as_mut_slice())!=GD_NONE: return false']
    lines.append(f'let bad=gc_saves_capabilities(caps: {lit(word(1))}, retain_empty: true, pos: 0, edit dst: dst.as_mut_slice())')
    lines.append('if bad.status!=GC_BLOCK_INVALID or bad.at!=0: return false')
    lines.append('if gc_saves_write_section(src: raw.as_slice(), compress: true, tag: 0, pos: 17, edit dst: dst.as_mut_slice())!=GD_NONE: return false')
    lines.append('if gc_saves_write_section(src: raw.as_slice(), compress: true, tag: 0, pos: 5, edit dst: dst.as_mut_slice())!=GD_NONE: return false')
    test('empty_caps',lines)


def digest_limits(lit):
    test('odd_resource',['var odd: FixedArray[u64, 1]=fixed_new()',
        'let h=gc_saves_digest(tick: 0, hz: 1, seed: 1, args: b"", allocator: 0, resources: odd.as_slice(), pending: b"", moves: b"", covers: false, messages: b"", cues: b"", emitted: 0, columns: odd.as_slice(), caps: b"")',
        'if h.code!=1: return false'])
