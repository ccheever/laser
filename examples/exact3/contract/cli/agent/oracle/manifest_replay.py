from pathlib import Path


def literal(s):
    data = bytes.fromhex(s) if s!='-' else b''
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


unpack = Path('values_test.in').read_text().split('fn cli_test_value')[0].split('\n',1)[1]
head = Path('manifest_test.in').read_text()
cases=[]
for i,line in enumerate(Path('manifest.tsv').read_text().splitlines()):
    *inputs,ok,answer=line.split('\t')
    assert len(inputs)==7
    params=[key+': '+literal(value) for key,value in zip(('packed','text','app','r','q','m','columns'),inputs)]
    params.extend(['success: '+('true' if ok=='1' else 'false'),'answer: '+literal(answer)])
    cases.append(f'pub fn test_cli_plan_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn cli_manifest_case('+', '.join(params)+')\n')
for module in ('routes','tool_schema','schema','agent_manifest'):
    body=head
    if module=='agent_manifest':
        # Exercise admission before a valid append. The truncated directory
        # and a short face tree must both leave this ordinal available.
        prepare=head.split('let d=')[1].splitlines()[0]
        short=prepare.replace('face.as_mut_slice()', 'face.as_mut_slice().take_mut(5)')
        body=body.replace('if d>0:\n\t\t\tif cli_prepare_face',
                          f'if d>0:\n\t\t\tif {short}!=-1: return false\n\t\t\tif cli_prepare_face')
        append=head.split('let appended=')[1].splitlines()[0]
        checks=[]
        for short_plan in ('plan.take(7)', 'plan.take(pn-1)'):
            call=append.replace('plan:,', 'plan: '+short_plan+',')
            checks.append('if '+call+'!=-2: return false')
        body=body.replace('let appended=', '\n\t\t'.join(checks)+'\n\t\tlet appended=')
    Path(module+'_test.lsrk').write_text('\n'.join([body,unpack,*cases]))
