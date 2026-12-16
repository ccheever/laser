"""Feed the stock provider's public output through the K request and reply protocol."""
import json
from pathlib import Path
from handoff import lit

folder=Path("shared/oracle")


def compare(c,stock):
    expected=json.loads((folder/"transfer.json").read_text())
    for checkout in (stock,c.work/"integrated"):
        c.write(checkout/"forma/examples/transfer.rs",(folder/"transfer.rs").read_text())
        env={"FORMA_ABI":str(c.abi)} if checkout.name=="integrated" else {}
        raw=c.cargo(checkout,"run","--jobs=1","-p","exact-forma","--example","transfer",env=env)
        assert json.loads(raw)==expected,"provider result changed"
    c.stage["transfer_providers"]=dict(output_bytes=len(expected["output"].encode()),
                                       imports=[row[3] for row in expected["rows"]])


def program():
    oracle=json.loads((folder/"transfer.json").read_text())
    out=['from "forma_types.lsrk" import FormaDesign, FormaFolding, FormaImport',
         'from "generation.lsrk" import FormaGeneration, forma_generation_create, forma_generation_bind',
         'from "folding.lsrk" import FormaFoldings, forma_folds_create, forma_folds_begin, forma_folds_finish',
         'from "transfer.lsrk" import FormaTransfer, FormaBaseline, forma_transfer_create, forma_export_dtcg, forma_export_reimport_against, forma_import_dtcg_import_with, forma_import_dtcg_pen_import_with, forma_transfer_imported, forma_transfer_exported, forma_transfer_marks, forma_transfer_publish']
    fields=("ops","offers","unmapped","counted","dials","pins","notes")
    packet=bytearray()
    def keep(x):
        if not isinstance(x,str):
            x=json.dumps(x,ensure_ascii=False,separators=(",",":"))
        offset=len(packet)
        b=x.encode()
        packet.extend(len(b).to_bytes(4,"little")+b)
        return offset
    baseline=keep(oracle["source"])
    exported=keep(oracle["output"])
    incoming=keep(oracle["incoming"])
    files=keep(oracle["files"])
    pen=keep(oracle["pen"])
    normal=keep("ui")
    pencil=keep("p")
    answers=[[keep(x) for x in row] for row in oracle["rows"]]
    marks=[keep(x) for x in oracle["marks"] or ["",""]]
    assert all(len(row)==len(fields) for row in answers)
    out+=['@export_abi','pub fn test_forma_transfer_providers() -> bool:']
    def emit(x):
        out.append('\t'+x)
    def expect(x):
        emit(f'if not ({x}): return false')
    emit('let packet=b"'+''.join(f'\\x{b:02x}' for b in packet)+'"')
    emit("var designs: Arena[FormaDesign]=arena_new(0)")
    emit("var folds: Arena[FormaFolding]=arena_new(0)")
    emit("var rows: Arena[FormaGeneration]=arena_new(0)")
    emit("var kept: Arena[FormaBaseline]=arena_new(0)")
    emit("var journal: Arena[FormaTransfer]=arena_new(0)")
    emit("var results: FixedArray[u8,24]=fixed_new()")
    expect("designs.push(FormaDesign(name: 4,axes: 0,dials: 0,tokens: 56,exports: 0,icons: 0,components: 0,params: 0))")
    emit("let revision=forma_generation_create(edit rows:,generation: 72,source: 0,text: packet.tail(4).take(packet.read_u32_le(0)),designs:,design: 0)")
    emit("var f=forma_folds_create()")
    emit("let h=forma_folds_begin(edit book: f,design: 0,probe: 0,tuples: 1,edit dst: results.as_mut_slice())")
    expect("h!=0 and forma_folds_finish(edit book: f,edit dst: results.as_mut_slice())==h")
    expect("folds.push(FormaFolding(design: 0,tokens: h,icons: h,tuples: 1,warnings: 0,fallbacks: 0,dials: 0))")
    expect("forma_generation_bind(edit rows:,index: revision,generation: 72,folds:,fold: 0,probe: 0,results: results.as_slice())")
    for j in range(4):
        emit(f"var q{j}=forma_transfer_create(rows:,revision:,generation: 72,serial: {j})")
    expect("forma_export_dtcg(edit job: q0)")
    expect(f"forma_transfer_exported(edit job: q0,generation: 72,output: {exported})")
    expect("forma_transfer_publish(edit rows: journal,job: q0)==0")
    emit("let file=journal.at(0).output")
    expect(f"packet.read_u32_le(file)=={len(oracle['output'].encode())} and packet.eq_at(file+4,{lit(oracle['output'])})")
    emit("let base=FormaBaseline(file:,digest: 1,keys: 2,axes: 3,mapping: 4)")
    emit(f"let edited=FormaBaseline(file: {incoming},digest: 1,keys: 2,axes: 3,mapping: 4)")
    expect("kept.push(base)")
    expect("forma_export_reimport_against(edit job: q1,incoming: edited,explicit: 0,kept:,fresh: base)")
    expect(f"forma_import_dtcg_import_with(edit job: q2,files: {files},prefix: {normal},baseline: {baseline})")
    expect(f"forma_import_dtcg_pen_import_with(edit job: q3,file: {pen},prefix: {pencil},baseline: {baseline})")
    for j,refs in enumerate(answers,1):
        args=",".join(f"{key}: {r}" for key,r in zip(fields,refs))
        emit(f"let reply{j}=FormaImport({args})")
        expect(f"forma_transfer_imported(edit job: q{j},generation: 72,answer: reply{j})")
        if j==3:
            present=oracle["marks"] is not None
            expect(f"forma_transfer_marks(edit job: q3,generation: 72,present: {str(present).lower()},dials: {marks[0]},pins: {marks[1]})")
            if present: refs[4:6]=marks
        expect(f"forma_transfer_publish(edit rows: journal,job: q{j})=={j}")
        emit(f"let r{j}=journal.at({j})")
        expect(f"r{j}.phase==3 and r{j}.baseline=={exported if j==1 else baseline} and r{j}.op=={j+1}")
        for key,r in zip(fields,refs):
            expect(f"r{j}.answer.{key}=={r}")
    emit("return journal.len==4")
    return "\n".join(out)+"\n"
