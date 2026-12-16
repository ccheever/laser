"""Turn stock table transcripts into K calls. All expected results come from Rust."""
import json
from pathlib import Path


def boolean(v):
    return str(v).lower()


def table(row,i,lit):
    head=f'\npub fn test_ses_table_{i}() -> bool:\n'
    if row[0]=="law":
        _,n,calls,seed,armed,(first,second),hits,left=row
        return head+f'\treturn ses_law(lines: {n}, calls: {boolean(calls)}, seed: {boolean(seed)}, armed: {armed}, first: {boolean(first)}, second: {boolean(second)}, hits: {hits}, unmet: {left})\n'
    lines=["var t: FixedArray[u32, 768]=fixed_new()","var pool: FixedArray[u8, 96]=fixed_new()",
           "var chosen: FixedArray[u32, 2]=fixed_new()"]
    words=[]
    errors=0
    for j,(op,key,method,kind,times,word,accepted,reply,hits,unmet,diagnostics) in enumerate(row[1]):
        restricted=boolean(method is not None)
        verb=lit(method or "")
        if op>1:
            slot=len(words)
            if word is not None:
                words.append((word,kind))
            assert accepted
            lines.append(f'if not ses_arm_case(edit t: t.as_mut_slice(), edit pool: pool.as_mut_slice(), op: {op}, name: {lit(key)}, restricted: {restricted}, method: {verb}, kind: {kind}, bounded: {boolean(times is not None)}, times: {times or 0}, slot: {slot}, expected: {lit(word or "")}): return false')
        else:
            lines.append(f'let p{j}=ses_fault_select(edit t: t.as_mut_slice(), pool: pool.as_slice(), name: {lit(key)}, fetch: {restricted}, method: {verb}, edit chosen: chosen.as_mut_slice())')
            if not accepted:
                lines.append(f'if p{j}!=0: return false')
            else:
                lines.append(f'if p{j}<=0: return false')
                if reply>=8:
                    slot=next(k for k,(_,v) in enumerate(words) if v==reply)
                    lines.append(f'if chosen[0]!=8 or chosen[1]!={slot}: return false')
                else:
                    lines.append(f'if chosen[0]!={reply}: return false')
                lines.append(f'if ses_fault_finish(edit t: t.as_mut_slice(), p: as_u32(p{j}), admitted: {boolean(op==1)})!={hits if op else 0}: return false')
        lines.append(f'if t[6]!={hits}: return false')
        for d in diagnostics[errors:]:
            slot=next(k for k,(w,_) in enumerate(words) if w in d)
            at=f'as_u32(p{j})' if op==0 else 'ses_fault_retired(edit t: t.as_mut_slice())'
            lines.append(f'let err{errors}={at}')
            lines.append(f'if err{errors}==0 or ses_fault_slot(t: t.as_slice(), p: err{errors})!={slot}: return false')
            lines.append(f'if not ses_diagnostic_case(t: t.as_slice(), p: err{errors}, word: {lit(words[slot][0])}, refused: {boolean(op==0)}, expected: {lit(d)}): return false')
            errors+=1
        lines.append('if ses_fault_retired(edit t: t.as_mut_slice())!=0: return false')
        prior="0"
        if unmet:
            lines.append(f'var mask{j}: u32=0')
        for h in range(len(unmet)):
            name=f'm{j}_{h}'
            lines.append(f'let {name}=ses_fault_next(t: t.as_slice(), prior: {prior})')
            lines.append(f'if {name}==0: return false')
            slot=f's{j}_{h}'
            lines.append(f'let {slot}=ses_fault_slot(t: t.as_slice(), p: {name})')
            for k,d in enumerate(unmet):
                which=next(q for q,(w,_) in enumerate(words) if f"`{w}`" in d)
                lines.append(f'if {slot}=={which} and ses_diagnostic_case(t: t.as_slice(), p: {name}, word: {lit(words[which][0])}, refused: false, expected: {lit(d)}): mask{j}=mask{j}|{1<<k}')
            prior=name
        if unmet:
            lines.append(f'if mask{j}!={(1<<len(unmet))-1}: return false')
        lines.append(f'if ses_fault_next(t: t.as_slice(), prior: {prior})!=0: return false')
    lines.append("return true")
    return head+''.join('\t'+l+'\n' for l in lines)


def packet(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def request(row,i,lit):
    head=f'\npub fn test_ses_request_{i}() -> bool:\n'
    if row[0]=="parse":
        _,text,status,raw,expected=row
        return head+f'\treturn ses_parse_case(text: {lit(text)}, status: {status}, packet: {packet(raw)}, expected: {packet(expected)})\n'
    _,method,url,body,raw,n,verb,target,payload,answer,message=row
    return head+f'\treturn ses_match_case(method: {lit(method)}, url: {lit(url)}, text: {lit(body or "")}, present: {boolean(body is not None)}, packet: {packet(raw)}, count: {n}, verb: {lit(verb)}, target: {lit(target)}, body: {packet(payload)}, answer: {answer}, message: {lit(message)})\n'


def literal(s):
    return 'b"'+''.join(f'\\x{x:02x}' for x in s.encode())+'"'


def payload(row,i):
    _,status,headers,body,(reply,pairs,content)=row
    n=sum(len((k+v).encode()) for k,v in headers)
    lines=[f'pub fn test_ses_payload_{i}() -> bool:',
           'var t: FixedArray[u32, 96]=fixed_new()',
           'var pool: FixedArray[u8, 8]=fixed_new()',
           'var rows: FixedArray[u32, 32]=fixed_new()',
           'var data: FixedArray[u8, 64]=fixed_new()',
           'var chosen: FixedArray[u32, 2]=fixed_new()',
           'let p=ses_fault_arm(edit t: t.as_mut_slice(), edit pool: pool.as_mut_slice(), op: 9, name: b"/reply", restricted: false, method: b"", kind: 0, bounded: false, times: 0, line: 0, slot: 0)',
           'if p<=1: return false',
           f'let slot=ses_fault_save(edit t: t.as_mut_slice(), p: as_u32(p), edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice(), word: b"word", status: {status}, body: {literal(body)}, count: {len(headers)}, header_bytes: {n})',
           'if slot<=0: return false']
    for k,v in headers:
        lines.append(f'if not ses_fault_header(edit rows: rows.as_mut_slice(), edit data: data.as_mut_slice(), slot: as_u32(slot), name: {literal(k)}, value: {literal(v)}): return false')
    lines+=['let hit=ses_fault_select(edit t: t.as_mut_slice(), pool: pool.as_slice(), name: b"/reply", fetch: true, method: b"GET", edit chosen: chosen.as_mut_slice())',
            'if hit!=p or chosen[0]!=8 or chosen[1]!=as_u32(slot): return false',
            f'if ses_fault_view(rows: rows.as_slice(), slot: chosen[1], field: 0)!={(reply<<32)+len(pairs)}: return false']
    for field,text in enumerate(["word",content]+[v for pair in pairs for v in pair],1):
        lines.append(f'if not ses_payload_read(rows: rows.as_slice(), data: data.as_slice(), slot: chosen[1], field: {field}, expected: {literal(text)}): return false')
    lines.append('return ses_fault_finish(edit t: t.as_mut_slice(), p: as_u32(hit), admitted: true)==1')
    return '\n'+lines[0]+'\n\t'+'\n\t'.join(lines[1:])+'\n'


def replay():
    lines=Path("oracle/replay.lsrk").read_text()
    rows=Path("oracle/vectors.jsonl").read_text().splitlines()
    for i,row in enumerate(rows):
        if json.loads(row)[0]=="payload":
            lines+=payload(json.loads(row),i)
            continue
        if json.loads(row)[0] in ("parse","match"):
            lines+=request(json.loads(row),i,literal)
            continue
        if json.loads(row)[0] in ("law","trace"):
            lines+=table(json.loads(row),i,literal)
            continue
        kind,name,variant,message,op,word,times=json.loads(row)
        lines+=f'\npub fn test_ses_reply_{i}() -> bool:\n'
        lines+=f'\treturn ses_reply_case(kind: {kind}, name: {literal(name)}, variant: {variant}, expected: {literal(message)}, op: {op}, word: {word}, times: {times})\n'
    return lines+Path("oracle/table_tests.lsrk").read_text()+Path("oracle/body_tests.lsrk").read_text()+Path("oracle/projection_tests.lsrk").read_text()+Path("oracle/output_tests.lsrk").read_text()
