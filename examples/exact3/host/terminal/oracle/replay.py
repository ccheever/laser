from pathlib import Path

def lit(value):
    return 'b"' + ''.join('\\x'+value[i:i+2] for i in range(1,len(value),2))+'"'

def replay(vectors):
    lines = []
    packed = {}
    events=[]
    keys=[]
    for line in vectors.splitlines():
        op, *v = line.split()
        if op in ("sextant","color","digit","snap","intersection","edge","pointer","header","pixel","evict","wrap","sgr","cluster","protocol","emit","fit","screen","field","poll","scroll","paste","queries","view"):
            packed.setdefault(op,[]).append(v)
            continue
        if op=="env":
            disabled,term,hint,expected=v
            expr=f'term_color_color_depth_detect(disabled: {disabled},term: b"{term[1:]}",hint: b"{hint[1:]}")=={expected}'
        elif op=="ibex":
            export,before,success,after=v
            echo=str(export=="echo").lower()
            expr=f'term_carrier(echo: {echo},before: {before},success: {success},after: {after})'
        elif op=="axis":
            a,w,b,t,x,y=v
            expr=f'term_grid_intersect_axis(a: {a},w: {w},b: {b},v: {t})=={((int(x)&0xffffffff)<<32)+int(y)}'
        elif op=="offer":
            space,kind,w,expected=v
            expr=f'term_measure_offer(space: {space},kind: {kind},width: f32_from_bits({w}))=={expected}'
        elif op=="columns":
            a,n=v
            expr=f'term_measure_columns(f32_from_bits({a}))=={n}'
        elif op=="url":
            url,y=v
            expr=f'term_grid_link_valid({lit(url)})=={y}'
        elif op=="format":
            name,a,b,c=v
            s=lit(name)
            expr=f'term_surface_pixel_format_parse({s})=={a} and term_surface_raster_mode_parse({s})=={b} and term_surface_scale_fit_parse({s})=={c}'
        elif op=="half":
            w,h,cols,rows,data=v
            expr=f'term_check_half(w: {w},h: {h},cols: {cols},rows: {rows},expected: {lit(data)})'
        elif op=="frame":
            w,h,d,n,status,need,error=v
            expr=f'term_check_frame_message(w: {w},h: {h},d: {d},n: {n},status: {status},need: {need},error: {lit(error)})'
        elif op=="slot":
            op,node,a,b,t,g,y,w,h,m,f,gen,ack,sub,pres,flush=v
            events.append(f'\tif term_surface_transition(edit slot: slot.as_mut_slice(),op: {op},node: {node},a: {a},b: {b},token: {t},guarded: {g})!={y}: return false')
            events.append(f'\tif slot[1]!={w} or slot[2]!={h} or slot[3]!={m} or slot[7]!={f} or slot[8]!={gen}: return false')
            if ack=="true":
                events.append(f'\tif slot[4]!={sub} or slot[5]!={pres} or slot[6]!={flush}: return false')
            continue
        elif op=="overlay":
            cols,tone,n,limit,head,rows,bg,fg=v
            expr=f'term_check_overlay(cols: {cols},tone: {tone},n: {n},limit: {limit},head: {head},rows: {rows},bg: {bg},fg: {fg})'
        elif op=="osc":
            data,y,a,b=v
            expr=f'term_check_osc(s: {lit(data)},code: {y},start: {a},end: {b})'
        elif op=="fixture":
            m,url,y,*texts=v
            expr=f'term_check_fixture(method: {lit(m)},url: {lit(url)})=={y}'
            for i,t in enumerate(texts):
                if i==3 and y!="0" or i>=4 and y=="0": continue
                expr+=f' and term_check_handler(op: {i},method: {lit(m)},url: {lit(url)},want: {lit(t)})'
        elif op=="key":
            spec,tag,chord=v
            expr=f'term_check_key(spec: {lit(spec)},tag: {tag},chord: {lit(chord)})'
        elif op=="decode":
            b,e,f,a,p,i=v
            keys.append(f'\tif not term_check_decode(edit st: st.as_mut_slice(),edit paste: paste.as_mut_slice(),bytes: {lit(b)},expect: {e},flush: {f},answer: {lit(a)},pending: {p},interaction: {i}): return false')
            continue
        else:
            raise ValueError(line)
        lines.append(expr)
    # Bound Pilot fuel and compiler cutpoint pressure per replay.
    cases=[f.read_text() for f in sorted(Path("oracle").glob("*_test.lsrk"))]
    for op,rows in packed.items():
        if op=="wrap":
            # Begin with a soft break to expose an inverted termination guard
            # before it can stall on an empty input. Keep all other cases.
            rows.sort(key=lambda v: not (v[0]=="_6162206364" and v[3]=="4" and v[4]=="true"))
        cases.extend(batch(op,rows))
    if keys:
        cases.extend(["pub fn test_term_key_trace() -> bool:","\tvar st: FixedArray[u32,23]=fixed_new()","\tvar paste: FixedArray[u8,128]=fixed_new()",*keys,"\treturn true"])
    if events:
        cases.extend(["pub fn test_term_slot_trace() -> bool:","\tvar slot: FixedArray[u64,9]=fixed_new()",*events,"\treturn true"])
    for i in range(0, len(lines), 16):
        cases.append(f"pub fn test_term_{i}() -> bool:")
        for expr in lines[i:i+16]:
            cases.append(f"\tif not ({expr}): return false")
        cases.append("\treturn true")
    return "\n".join(cases)+"\n"

# Group fixed-shape vectors to avoid generating a native function per input.
def batch(op,rows):
    layout,condition={
        "intersection":("iiiixu","term_grid_intersect_axis(a:,w: b,b: c,v: d)==e and term_grid_intersect_fault(x: a,y: 0,w: b,h: 1,u: c,v: 0,c: d,d: 1)==f and term_grid_intersect_fault(x: 0,y: a,w: 1,h: b,u: 0,v: c,c: 1,d: d)==f"),
        "edge":("iiiiiiuu","term_check_edge(x: a,y: b,w: c,h: d,c: e,r: f,release: g,checked: h)"),
        "protocol":("hbhhu","term_image_protocol(request: a,mux: b,term: c,program: d)==e"),
        "emit":("uuh","term_check_protocol(protocol: a,len: b,expected: c)"),
        "cluster":("hxu","term_measure_natural(a)==b and term_measure_cluster_cols(a)==c"),
        "fit":("iiuuuuuh","term_check_fit(w: a,h: b,sw: c,sh: d,fit: e,cw: f,ch: g,answer: h)"),
        "screen":("uuuhhbuh","term_check_screen(mode: a,w: b,h: c,data: d,prev: e,prior: f,at: g,expected: h)"),
        "field":("hhhubbh","term_check_field(text: a,offsets: b,widths: c,limit: d,multi: e,secure: f,answer: g)"),
        "poll":("uuuu","term_unix_ready(input: a,wake: b,extra: c,rd: 1,wr: 2,hup: 4,err: 8)==d"),
        "scroll":("uuuuuhu","term_check_float(value: term_host_scroll(rel: f32_from_bits(a),h: f32_from_bits(b),view: f32_from_bits(c),cur: f32_from_bits(d),content: f32_from_bits(e),block: f),bits: g)"),
        "paste":("hbh","term_check_paste(s: a,multi: b,expected: c)"),
        "queries":("hu","term_vt_queries(a)==b"),
        "view":("uuuuuuu","term_check_view(total: a,top: b,rows: c,overlay: d,layer: e,start: f,show: g)"),
        "sgr":("xxuh","term_check_sgr(before: a,after: b,depth: c,expected: d)"),
        "wrap":("hhhubbh","term_check_wrap(text: a,offsets: b,widths: c,limit: d,wrap: e,pre: f,answer: g)"),
        'sextant':('uu','term_raster_sextant_char(a)==b'),
        'color':('uuuss','term_color_reduce(depth: a,rgb: b)==c and term_check_color(depth: a,rgb: b,bg: false,expected: d) and term_check_color(depth: a,rgb: b,bg: true,expected: e)'),
        'digit':('ut','term_check_color(depth: 24,rgb: a*65793,bg: false,expected: b)'),
        'snap':('uuiiii','term_check_snap(a:,b:,x: c,y: d,w: e,h: f)'),
        'pointer':('uiiuuu','term_check_pointer(kind: a,c: b,r: c,hit: d,s: e,first: f)'),
        'header':('hx','term_image_header(a)==b'),
        'pixel':('huuuuu','term_image_decoded_at(rgba: a,w: b,h: c,x: d,y: e)==f'),
        'evict':('huuubu','term_check_evict(src: a,charge: as_u64(b),limit: as_u64(c),cap: d,prune: e,mask: f)'),
    }[op]
    condition=condition.replace('prune: e,mask: f)','prune: e)==f')
    data=bytearray()
    for row in rows:
        assert len(row)==len(layout)
        reads=[]
        for key,t,v in zip('abcdefgh',layout,row):
            if t in "hst":
                raw=bytes.fromhex(v[1:]) if t=="h" else (v[1:] if t=="s" else v).encode()
                data.extend(len(raw).to_bytes(4,"little"))
                data.extend(raw)
                reads.extend([f"let n{key}=src.read_u32_le(p)","p+=4",
                              f"let {key}=src.tail(p).take(n{key})",f"p+=n{key}"])
            else:
                size=8 if t=="x" else 4
                val=int(v=="true") if t=="b" else int(v)
                data.extend(val.to_bytes(size,"little",signed=t=="i"))
                expr=f'src.read_u{size*8}_le(p)'
                if t=="i": expr=f'as_i32({expr})'
                if t=="b": expr+='!=0'
                reads.extend([f"let {key}={expr}",f"p+={size}"])
    yield f"pub fn test_term_{op}() -> bool:"
    yield "\tfacets fuel"
    yield "\tlet src="+lit("_"+data.hex())
    yield "\tvar p: u32=0"
    yield f"\tfor j in 0..<{len(rows)}:"
    for read in reads: yield "\t\t"+read
    yield f"\t\tif not ({condition}): return false"
    yield "\treturn p==src.len"
