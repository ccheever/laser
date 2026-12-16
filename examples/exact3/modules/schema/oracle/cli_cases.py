"""Exercise the bytes read by the CLI with fixed, independently harvested answers."""
import json,struct
from pathlib import Path
from replay import join,literal
from selection import select

order=[f for p in ('order','cli-order') for f in Path('oracle/'+p).read_text().splitlines()]
cli_files=['shared/cli_transfers.lsrk','admission/check_transfer.lsrk','admission/module_transfer.lsrk',
           'admission/inspect.lsrk','parse/output.lsrk','manual/words.lsrk',
           'shared/receipt.lsrk','release/receipt_client.lsrk']
def consumers():
    root=Path('../../cli')
    cli=join([root/p for p in cli_files])
    # Select the consumers and their actual helpers without bringing in
    # a second copy of the CLI's vendored schema readers.
    edge='fn ms_consumers() -> unit:\n  xcli_manifest_error xcli_m_entries xcli_push_receipt\n'
    return select(cli+'\n'+edge,'consumers').split('fn ms_consumers()')[0]

def word(n):
    return struct.pack('<I',n)
def text(s):
    data=s.encode()
    return word(len(data))+data

def program(link=False):
    src=join(order)
    if link:src+='\n'+consumers()
    tests=[]
    def add(name,lines):
        tests.append('@export_abi\npub fn test_cli_'+name+'() -> bool:\n  facets no_gc, fuel\n  '+
                     '\n  '.join(lines+['return true'])+'\n')
    def buf(names,size=16384):
        return [f'var {x}: FixedArray[u8,{size}]=fixed_new()' for x in names.split()]
    def eq(b,v):
        return f'if not {b}.as_slice().eq_at(0,{literal(v)}): return false'
    receipts={}
    for i,line in enumerate(Path('oracle/cli-fixtures.jsonl').read_bytes().splitlines()):
        mode,s,want=json.loads(line)
        raw=literal(s.encode())
        if mode=='manifest':
            lines=buf('b',256)+[f'let r=schema_manifest_error(raw: {raw}, operation: 1, edit dst: b.as_mut_slice())']
            if want is None:
                lines+=['if r.status!=0: return false']
            else:
                message,at=want
                tape=word(0)+text('app.json')+text(message)
                location=len(tape)
                tape+=word(4)+word(16)+word(at)*2
                lines+=[f'if r.status!={len(tape)} or r.operation!=1 or r.message!=16 or r.location!={location}: return false',eq('b',tape)]
                if link:
                    lines+=['let error=XcliManifestError(message: r.message, location: r.location, operation: r.operation)',
                            f'if xcli_manifest_error(row: error, b: b.as_slice().take({len(tape)}), size: {len(s.encode())})!=1: return false']
            add('manifest_'+str(i),lines)
            continue
        lines=buf('doc stage loan')+[f'let n=schema_release_read(raw: {raw}, edit index: doc.as_mut_slice(), edit stage: stage.as_mut_slice(), edit dst: loan.as_mut_slice())']
        if want is None:
            lines+=['if n!=-2: return false']
        else:
            typed,display,compact=want
            typed,display=bytes.fromhex(typed),bytes.fromhex(display)
            receipts[s]=typed,display
            lines+=[f'if n!={len(typed)}: return false',eq('loan',typed),
                    'let s=loan.as_slice().take(as_u32(n))',
                    f'if schema_inspection_display(s:, edit dst: stage.as_mut_slice())!={len(display)}: return false',eq('stage',display)]
            if link:
                lines+=['var count: u32=0',
                        f'if not xcli_m_entries(row: stage.as_slice().take({len(display)}), start: {4+int.from_bytes(display[:4],"little")}, edit d: doc.as_mut_slice(), edit p: count): return false',
                        'if count==0: return false',
                        f'if xcli_push_receipt(state: b"", native: s, syntax: b"", trailing: b"", edit dst: doc.as_mut_slice())!={len(typed)+1}: return false',
                        'if doc[0]!=3 or not ms_is_text(a: doc.as_slice().tail(1).take(s.len), b: s): return false']
            if i==0:
                lines+=[f'if schema_inspection_display(s:, edit dst: stage.as_mut_slice().take_mut({len(display)-1}))!=-1: return false',
                        f'if schema_inspection_display(s:, edit dst: stage.as_mut_slice().take_mut({len(display)}))!={len(display)}: return false']
        add('receipt_'+str(i),lines)
    for i,row in enumerate(Path('oracle/vectors.jsonl').read_bytes().splitlines()):
        job,s,ok,answer=json.loads(row)
        if job not in ('release_for','release','inspect'):continue
        value=answer.encode()
        status=len(value) if ok else -3-len(value)
        lines=buf('work compact')+['let src='+literal(bytes(s))]
        if job=='release_for':
            lines+=buf('receipt display')+['let r=schema_local_release(s: src, edit work: work.as_mut_slice(), edit compact: compact.as_mut_slice(), edit receipt: receipt.as_mut_slice(), edit display: display.as_mut_slice())',
                                         f'if r.status!={status}: return false']
            if ok:
                a,b=receipts[answer]
                lines+=[f'if r.receipt!={len(a)} or r.display!={len(b)}: return false',eq('receipt',a),eq('display',b)]
            else:lines+=['if r.receipt!=0 or r.display!=0: return false']
        else:
            lines+=[f'if schema_local_inspect(s: src, optional: {str(job=="release").lower()}, edit work: work.as_mut_slice(), edit dst: compact.as_mut_slice())!={status}: return false']
        if value:lines.append(eq('compact',value))
        add(job+'_'+str(i),lines)
    return src+'\n'+Path('oracle/cli_edges.lsrk').read_text()+'\n'+'\n'.join(tests)
