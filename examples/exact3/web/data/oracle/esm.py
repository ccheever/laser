import json
from pathlib import Path
from entry import array


def tests(literal):
    def text(s):
        return literal(s.encode().hex())

    def flag(v):
        return str(v).lower()

    blocks=[]
    for i,line in enumerate(Path('oracle/esm.jsonl').read_text().splitlines()):
        op,src,*args,expected=json.loads(line)
        block=[]
        if op in ('global','prop'):
            block.append(f'return web_data_forbidden(name: {text(src)}, global_ref: {flag(op=="global")})=={flag(expected)}')
        else:
            if op=='edits':
                removals,repl=args
                rows=[]
                store=''
                for start,end,piece in repl+[[s,e,''] for s,e in removals]:
                    rows.extend([start,end,len(store.encode()),len(piece.encode())])
                    store+=piece
                table=array(block,'rows',rows)
                call=f'web_data_apply_edits(src: {text(src)}, replacements: {text(store)}, rows: {table}, '
            if op=='route':
                call=f'web_data_wire_route_gates(head: {text(src)}, repeat: {flag(args[0])}, '
            if op=='wire':
                call=f'web_data_wire(runtime: {text(src)}, enabled: {flag(args[0])}, delivery: {flag(args[1])}, keyed: false, pages: false, repeat: false, '
                array(block,'detail',[],1)
                expected=expected.get('Ok')
            if op=='runtime':
                table=array(block,'empty',[])
                call=f'web_data_runtime(path: {text(src)}, store: b"", spans: {table}, exports: 0, local: {flag(args[0])}, keyed: false, pages: false, page_calls: false, '
            n=len(expected.encode()) if expected is not None else 512
            array(block,'dst',[],n,'u8')
            call+='edit dst: dst.as_mut_slice()'+(', edit detail: detail.as_mut_slice()' if op=='wire' else '')+')'
            block.append(f'let n={call}')
            if expected is None:
                block.append('return n==-3 and detail[0]==5')
            else:
                block.append(f'return n=={n} and dst.as_slice().eq_at(0,{text(expected)})')
        blocks.append(f'pub fn test_web_data_{op}_{i}() -> bool:\n\t'+'\n\t'.join(block))
    return '\n'.join(blocks)+'\n'
