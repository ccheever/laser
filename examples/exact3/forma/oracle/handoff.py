"""Check the published K interfaces against the same Rust public calls."""
import json
from pathlib import Path

folder = Path("shared/oracle")


def compare(c, stock):
    rows = []
    for checkout in (stock, c.work / "integrated"):
        c.write(checkout / "forma/examples/handoff.rs", (folder / "handoff.rs").read_text())
        env = {"FORMA_ABI":str(c.abi)} if checkout.name == "integrated" else {}
        raw = c.cargo(checkout, "run", "--jobs=1", "-p", "exact-forma", "--example", "handoff", env=env)
        rows.append(json.loads(raw))
    assert rows[0] == rows[1], "stock and K-backed checker disagree"
    expected = json.loads((folder / "handoff.json").read_text())
    assert rows[0] == expected, "handoff fixture drift"
    c.stage["shared_overrides"] = {"stock":len(rows[0]["probes"]), "integrated":len(rows[1]["probes"])}


def lit(s):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in s.encode()) + '"'


def counted(s):
    return len(s.encode()).to_bytes(4, "little") + s.encode()


def eq(at, bs):
    literal = ''.join(f'\\x{x:02x}' for x in bs)
    return f'data.eq_at({at},b"{literal}")'


def program():
    # Use the typed checker callbacks as supplied. The independent reads
    # come from Folding::value, not a CSS or scalar reparse.
    oracle = json.loads((folder / "handoff.json").read_text())
    out = ['from "design.lsrk" import FormaDesignRows, forma_design_create, forma_design_parse, forma_design_resolve, forma_design_probe, forma_design_select, forma_design_find, forma_design_value',
           'from "folding.lsrk" import FormaFoldings, forma_folds_create, forma_folds_begin, forma_folds_value, forma_folds_icon, forma_folds_refuse, forma_folds_finish, forma_folds_probe, forma_folds_error, forma_folds_find, forma_folds_timing',
           '@export_abi', 'pub fn test_forma_lower_handoff() -> bool:']
    def emit(line):
        out.append('\t'+line)
    def expect(expr):
        emit(f"if not ({expr}): return false")
    for k, typ, n in [('src','u8',4096),('parsed','u8',2048),('lines','u32',160),
                      ('words','u32',512),('tmp','u8',512),('store','u8',4096),
                      ('chosen','u32',1)]:
        emit(f"var {k}: FixedArray[{typ},{n}]=fixed_new()")
    emit("var d=forma_design_create()")
    emit("var f=forma_folds_create()")
    for key,home,source,band in [('app','app',7,0),('lib','lib/view',35,268435456)]:
        emit(f'let {key}=forma_design_parse(edit book: d,src: {lit(oracle[key])},home: {lit(home)},source: {source},band: {band},edit lines: lines.as_mut_slice(),edit words: words.as_mut_slice(),edit tmp: tmp.as_mut_slice(),edit parsed: parsed.as_mut_slice(),edit dst: src.as_mut_slice())')
        expect(f"({key}>>32)==0")
    emit("let design=src.as_slice().take(d.end)")
    emit("let home=forma_design_resolve(book: d,data: design,name: b\"Card.gap\")")
    expect(f"home!=0 and home==forma_design_resolve(book: d,data: design,name: {lit(oracle['full'])})")
    expect("design.read_u32_le(home+4)==35")
    emit('let param=forma_design_find(book: d,data: design,tag: 6,name: b"Card.gap")')
    expect("param!=0")
    expect(f'd.probes=={len(oracle["probes"])}')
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
        emit(f'let h{i}=forma_folds_begin(edit book: f,design: home,probe: {key},tuples: {r.get("tuples",0)},edit dst: store.as_mut_slice())')
        expect(f'h{i}!=0')
        checks.append(f'forma_folds_probe(book: f,data:,design: home,probe: {key})==h{i}')
        checks.append(f'data.read_u32_le(h{i}+12)=={r.get("tuples",0)} and data.read_u32_le(h{i}+16)=={len(r.get("errors",[]))}')
        prev = '0'
        for j,(name,kind,tuple_id,css,variant,bits,lookup,raw) in enumerate(r.get('values',[])):
            counts[0]+=1
            expect(f'forma_folds_value(edit book: f,name: {lit(name)},css: {lit(css)},kind: {kind},tuple: {tuple_id},variant: {variant},bits: {bits},edit dst: store.as_mut_slice())')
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
            expect(f'forma_folds_icon(edit book: f,name: {lit(name)},sf: {sf},material: {material},svg: {svg},present: {mask},edit dst: store.as_mut_slice())')
            row=f'icon{i}_{j}'
            checks.append(f'let {row}=forma_folds_find(data:,h: h{i},name: {lit(name)},tuple: 0,icon: true)')
            checks.append(f'{row}!=0 and data.read_u32_le({row}+8)=={mask}')
            checks.append(eq(f'{row}+12', b''.join(counted(s or '') for s in [name,*fields])))
        for j,(line,col,code,message) in enumerate(r.get("errors",[])):
            counts[2]+=1
            expect(f'forma_folds_refuse(edit book: f,line: {line},col: {col},id: {lit(code)},message: {lit(message)},edit dst: store.as_mut_slice())')
            row=f'err{i}_{j}'
            checks.append(f'let {row}=forma_folds_error(data:,h: h{i},i: {j})')
            checks.append(f'{row}!=0 and data.read_u32_le({row}+4)=={line} and data.read_u32_le({row}+8)=={col}')
            checks.append(eq(f'{row}+12', counted(code)+counted(message)))
        expect(f'forma_folds_finish(edit book: f,edit dst: store.as_mut_slice())==h{i}')
    assert min(counts)>0 and len(oracle['probes'])==3
    emit('let data=store.as_slice().take(f.end)')
    for item in checks:
        if item.startswith("let "):
            emit(item)
        else:
            expect(item)
    emit("return true")
    return "\n".join(out)+"\n",dict(zip(("values","icons","errors"),counts))
