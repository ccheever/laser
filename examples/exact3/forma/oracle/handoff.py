"""Check the published K interfaces against the same Rust public calls."""
import json
from pathlib import Path

folder = Path("shared/oracle")


def materialized(c):
    oracle = json.loads((folder / "handoff.json").read_text())
    number = len(oracle["probes"])
    rows = json.loads(c.run("node", c.oracle / "materialize.mjs", c.work / "test_handoff.wasm", str(number)))
    assert len(rows)==number
    return [bytes.fromhex(row) for row in rows]


def consumer(source, packets):
    # Reuse the production syntax decoder. The 20-byte prefix has links
    # and locations. The replacement may have its own original line.
    body = Path("oracle/adapter/syntax.rs").read_text()
    decoder = body[body.index("struct Row"):body.index("pub(crate) fn diagnostics")]
    decoder += body[body.index("fn design("):body.index("/// Parse into")]
    decoder = decoder.replace("        let n=Row(bytes)", """        let value_line=Row(&bytes[16..]).word();
        bytes=&bytes[20..];
        let n=Row(bytes)""").replace("r.value(line)", "r.value(value_line)")
    decoder += "use exact_forma::{Design, At, Axis, Dial, DialKind, Token, When, Component, Param};\n"
    path = []
    for i, raw in enumerate(packets):
        name = f"probe-{i}.bin"
        (source.parent / name).write_bytes(raw)
        path.append(f'include_bytes!("{name}").as_slice()')
    text = (folder / "handoff.rs").read_text()
    start = text.index("        let mut d = app.clone();")
    finish = text.index("        let outcome =", start)
    text = text[:start] + """
        let rows = [""" + ",".join(path) + """];
        let input = match std::env::args().nth(1).as_deref() {
            Some("skip") => &[][..],
            Some("replace") => rows[(probes.len()+1)%rows.len()],
            _ => rows[probes.len()],
        };
        let d = design(input);
        assert_eq!((d.tokens.len(),d.icons.len(),d.params.len()),(3,1,1));
        assert_eq!(d.tokens[0].value.line,5);
        assert_eq!(d.tokens[2].name.line,268435456+4);
        assert_eq!(d.icons[0].value.line,268435456+6);
        let param = &d.params[0];
        assert!(param.whens.is_empty() && param.name.line==9);
        assert_eq!((param.value.line,param.value.col,&param.value.value),(value.line,value.col,&value.value));
""" + text[finish:]
    return decoder + text.replace("joined: lib.tokens, joined_icons: lib.icons", "joined: vec![], joined_icons: vec![]")


def compare(c, stock):
    import transfers, probe_cases
    probe_cases.compare(c, stock)
    transfers.compare(c,stock)
    packets = materialized(c)
    rows = []
    for checkout in (stock, c.work / "integrated"):
        example = checkout / "forma/examples/handoff.rs"
        example.parent.mkdir(exist_ok=True,parents=True)
        c.write(example, consumer(example, packets) if checkout.name=="integrated" else (folder / "handoff.rs").read_text())
        env = {"FORMA_ABI":str(c.abi)} if checkout.name == "integrated" else {}
        raw = c.cargo(checkout, "run", "--jobs=1", "-p", "exact-forma", "--example", "handoff", env=env)
        rows.append(json.loads(raw))
    assert rows[0] == rows[1], "stock and K-backed checker disagree"
    expected = json.loads((folder / "handoff.json").read_text())
    assert rows[0] == expected, "handoff fixture drift"
    # Passing either no producer output or the next well-formed answer
    # must invalidate the integrated caller's independent observations.
    binary = c.target_dir / "integrated/release/examples/handoff"
    for fault in ("skip", "replace"):
        c.run(binary, fault, reject=True)
    c.stage["shared_rejected_packets"] = ["skip","replace"]
    c.stage["shared_overrides"] = {"stock":len(rows[0]["probes"]), "integrated":len(rows[1]["probes"])}


def lit(s):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in s.encode()) + '"'


def counted(s):
    return len(s.encode()).to_bytes(4, "little") + s.encode()


def eq(at, bs):
    literal = ''.join(f'\\x{x:02x}' for x in bs)
    return f'data.eq_at({at},b"{literal}")'


def program(direct=False):
    # Use the typed checker callbacks as supplied. The independent reads
    # come from Folding::value, not a CSS or scalar reparse.
    oracle = json.loads((folder / "handoff.json").read_text())
    out = ['from "forma_types.lsrk" import FormaDesign, FormaFolding',
           'from "materialize.lsrk" import forma_materialize, forma_probe_fold',
           'from "design.lsrk" import FormaDesignRows, forma_design_create, forma_design_parse, forma_design_resolve, forma_design_probe, forma_design_select, forma_design_find, forma_design_value',
           'from "folding.lsrk" import FormaFoldings, forma_folds_create, forma_folds_begin, forma_folds_value, forma_folds_icon, forma_folds_refuse, forma_folds_probe, forma_folds_error, forma_folds_find, forma_folds_timing',
           '@export_abi', 'pub fn test_forma_lower_handoff() -> bool:']
    def emit(line):
        out.append('\t'+line)
    def expect(expr):
        emit(f"if not ({expr}): return false")
    if direct:
        omit = ("forma_probe_fold","forma_folds_begin","forma_folds_value","forma_folds_icon","forma_folds_refuse")
        for name in omit:
            out = [line.replace(", " + name, "") for line in out]
        out.insert(0,'from "probe.lsrk" import forma_check_probe')
    for k, typ, n in [('src','u8',4096),('parsed','u8',2048),('lines','u32',160),
                      ('words','u32',512),('tmp','u8',512),('store','u8',4096),
                      ('chosen','u32',1)]:
        if direct and typ=='u8':
            emit(f'var {k}: Arena[u8]=arena_new(0)')
            emit(f'for j in 0..<{n}:')
            emit(f'\tif not {k}.push(0): return false')
        else:
            emit(f"var {k}: FixedArray[{typ},{n}]=fixed_new()")
    emit("var designs: Arena[FormaDesign]=arena_new(0)")
    emit("var folds: Arena[FormaFolding]=arena_new(0)")
    emit("var d=forma_design_create()")
    emit("var f=forma_folds_create()")
    for key,home,source,band in [('app','app',7,0),('lib','lib/view',35,268435456)]:
        emit(f'let {key}=forma_design_parse(edit book: d,src: {lit(oracle[key])},home: {lit(home)},source: {source},band: {band},edit lines: lines.as_mut_slice(),edit words: words.as_mut_slice(),edit tmp: tmp.as_mut_slice(),edit parsed: parsed.as_mut_slice(),edit dst: src.as_mut_slice())')
        expect(f"({key}>>32)==0")
    emit("let design=src.as_slice().take(d.end)")
    prefix = out[out.index('pub fn test_forma_lower_handoff() -> bool:')+1:]
    emit("let home=forma_design_resolve(book: d,data: design,name: b\"Card.gap\")")
    expect(f"home!=0 and home==forma_design_resolve(book: d,data: design,name: {lit(oracle['full'])})")
    expect("design.read_u32_le(home+4)==35")
    emit('let param=forma_design_find(book: d,data: design,tag: 6,name: b"Card.gap")')
    expect("param!=0")
    expect(f'd.probes=={len(oracle["probes"])}')
    if direct:
        emit("var table: Arena[u8]=arena_new(0)")
        emit("for j in 0..<8192:")
        emit("\tif not table.push(0): return false")
    else:
        emit("var table: FixedArray[u8,8192]=fixed_new()")
    emit("var end: u32=4")
    if direct:
        # One declaration supplied by the consumer. K selects the first
        # matching override and resolves its references in the checker.
        defs=(1).to_bytes(4,'little')*2
        defs+=b''.join(counted(t) for t in ['param.lib.Card.gap',oracle['full'],'length','6px'])
        defs+=bytes(4)+counted('lib/view#Card')
        emit('let defs='+lit(defs.decode()))
        args=[]
        for name in ('packet','filtered','tab','digits','graph','work','tmp','buf','icons','vals','err','result'):
            typ='u32' if name in ('tab','digits','graph','work') else 'u8'
            local='probe_'+name
            n={'tab':512,'graph':384,'work':256,'digits':256}.get(name,8192)
            if typ=='u8':
                emit(f'var {local}: Arena[u8]=arena_new(0)')
                emit(f'for j in 0..<{n}:')
                emit(f'\tif not {local}.push(0): return false')
            else:
                emit(f'var {local}: FixedArray[{typ},{n}]=fixed_new()')
            args.append(f'edit {name}: {local}.as_mut_slice()')
        def run(design,probe,limit=''):
            return (f'forma_check_probe(designs:,design: {design},probe: {probe},rows: table.as_slice().take(end),'
                    'bindings: defs,vocab: b"",authored: false,'+','.join(args)+
                    f',edit book: f,edit dst: store.as_mut_slice(){limit},edit folds:)')
    checks = []
    counts = [0,0,0]
    for i,(line,col,text,r) in enumerate(oracle["probes"]):
        key = f'probe{i}'
        emit(f'let {key}=forma_design_probe(book: d,data: design,i: {i})')
        emit(f'chosen[0]={key}')
        emit(f'let selected{i}=forma_design_select(data: design,row: param,chosen: chosen.as_slice())')
        expect(f'selected{i}=={key} and design.read_u32_le(selected{i}+28)=={line}')
        emit(f'let v{i}=forma_design_value(data: design,row: selected{i})')
        expect(f'design.read_u32_le(v{i})=={col} and design.eq_at(v{i}+8,{lit(text)})')
        emit(f'end=forma_materialize(data: design,chosen: chosen.as_slice(),stem: b"",at: end,edit dst: table.as_mut_slice(),edit designs:)')
        expect(f'end!=0 and designs.len=={i+1} and designs.at({i}).params!=0')
        if direct:
            if i==1:
                emit('let before=f.end')
                expect(run(1,'probe0')+'==0')
                expect(run(1,key,'.take_mut(before+70)')+'==0')
                expect('f.count==1 and f.active==0 and f.end==before and folds.len==1')
            emit(f'let h{i}='+run(i,key))
            expect(f'h{i}!=0 and h{i}!=0xffffffff')
        else:
            emit(f'let h{i}=forma_folds_begin(edit book: f,design: {i},probe: {key},tuples: {r.get("tuples",0)},edit dst: store.as_mut_slice())')
            expect(f'h{i}!=0')
        checks.append(f'forma_folds_probe(book: f,data:,design: {i},probe: {key})==h{i}')
        checks.append(f'data.read_u32_le(h{i}+12)=={r.get("tuples",0)} and data.read_u32_le(h{i}+16)=={len(r.get("errors",[]))}')
        prev = '0'
        for j,(name,kind,tuple_id,css,variant,bits,lookup,raw) in enumerate(r.get('values',[])):
            counts[0]+=1
            if not direct: expect(f'forma_folds_value(edit book: f,name: {lit(name)},css: {lit(css)},kind: {kind},tuple: {tuple_id},variant: {variant},bits: {bits},edit dst: store.as_mut_slice())')
            row=f'x{i}_{j}'
            checks.append(f'let {row}=forma_folds_find(data:,h: h{i},name: {lit(name)},tuple: {tuple_id},icon: false)')
            checks.append(f'{row}!=0 and data.read_u32_le({row}+4)=={kind} and data.read_u32_le({row}+12)=={variant} and data.read_u64_le({row}+16)=={raw}')
            checks.append(eq(f'{row}+24', counted(name)+counted(lookup)))
            if kind in (5,6) and not tuple_id:
                checks.append(f'forma_folds_timing(data:,h: h{i},after: {prev})=={row}')
                prev=row
        checks.append(f'forma_folds_timing(data:,h: h{i},after: {prev})==0')
        for j,(name,*fields) in enumerate(r.get("icons",[])):
            counts[1]+=1
            mask=sum(1<<k for k,s in enumerate(fields) if s is not None)
            sf,material,svg=(lit(s or "") for s in fields)
            if not direct: expect(f'forma_folds_icon(edit book: f,name: {lit(name)},sf: {sf},material: {material},svg: {svg},present: {mask},edit dst: store.as_mut_slice())')
            row=f'icon{i}_{j}'
            checks.append(f'let {row}=forma_folds_find(data:,h: h{i},name: {lit(name)},tuple: 0,icon: true)')
            checks.append(f'{row}!=0 and data.read_u32_le({row}+8)=={mask}')
            checks.append(eq(f'{row}+12', b''.join(counted(s or '') for s in [name,*fields])))
        for j,(line,col,code,message) in enumerate(r.get("errors",[])):
            counts[2]+=1
            if not direct: expect(f'forma_folds_refuse(edit book: f,line: {line},col: {col},id: {lit(code)},message: {lit(message)},edit dst: store.as_mut_slice())')
            row=f'err{i}_{j}'
            checks.append(f'let {row}=forma_folds_error(data:,h: h{i},i: {j})')
            checks.append(f'{row}!=0 and data.read_u32_le({row}+4)=={line} and data.read_u32_le({row}+8)=={col}')
            checks.append(eq(f'{row}+12', counted(code)+counted(message)))
        if not direct: expect(f'forma_probe_fold(designs:,design: {i},probe: {key},warnings: 0,fallbacks: 0,dials: 0,edit book: f,edit dst: store.as_mut_slice(),edit folds:)==h{i}')
    assert min(counts)>0 and len(oracle['probes'])==3
    emit('let data=store.as_slice().take(f.end)')
    for item in checks:
        if item.startswith("let "):
            emit(item)
        else:
            expect(item)
    emit("return folds.len==2 and folds.at(0).tokens==h0 and folds.at(1).icons==h1 and f.count==3")
    if direct:
        return "\n".join(out)+"\n",dict(zip(("values","icons","errors"),counts))
    out += ["", "@export_abi", "pub fn forma_handoff_input(index: u32,edit dst: Slice[u8]) -> u32:"]
    out += [line.replace('return false', 'return 0') for line in prefix if not any(w in line for w in ('var store:', 'var folds:', 'var f='))]
    emit("if index>=d.probes: return 0")
    emit("chosen[0]=forma_design_probe(book: d,data: design,i: index)")
    emit('return forma_materialize(data: design,chosen: chosen.as_slice(),stem: b"",at: 4,edit dst:,edit designs:)')
    return "\n".join(out)+"\n",dict(zip(("values","icons","errors"),counts))
