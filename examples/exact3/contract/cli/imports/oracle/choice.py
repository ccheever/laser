import csv,os,hashlib,json,subprocess
from pathlib import Path
def prepare(folder,rust):
    src=(rust/'contract/cli/src/sources/helpers.rs').read_text()
    body=src[src.index('pub(super) fn unknown'):src.index('/// A ' + chr(96)+'use'+chr(96)+' refused')].replace('pub(super) ','')
    adapted=body.split('{')[0].replace('fn unknown','fn adapted')+'{\n'+(folder/'choice_adapter.rs').read_text()+'}\n'
    (folder/'unknown.rs').write_text(body+adapted)
    (folder/'choice_tests.lsrk').write_text((folder/'choices.lsrk').read_text()+'\n'+(folder/'choices_test.lsrk').read_text())
    files=['choices.lsrk','choices_test.lsrk','choice_adapter.rs','choice.py','choice_cases.rs','unknown.rs',
           'shared.lsrk','workspace_policy.lsrk','text.lsrk','name_table.lsrk']
    return {k:hashlib.sha256((folder/k).read_bytes()).hexdigest() for k in files}

def sweep(folder,dest,rust):
    inputs=prepare(folder,rust)
    prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    fast='cat choices.lsrk choices_test.lsrk > fast.lsrk && "$LASER" test fast.lsrk'
    compare=('"$LASER" build choices.lsrk --release --lean --emit-abi abi --static-lib libchoices.a'
             ' && rustc --edition=2024 -Awarnings -O choice_cases.rs -L native=. -l static=choices -o compare && ./compare 15000')
    args=['kmutate','choices.lsrk','--root','.', '--jobs','2','--max','40','--seed','1','--timeout','240',
          '--out',str(dest/'choices-audit.tsv'),'--fast',prefix+fast,'--run',prefix+fast+' && '+compare]
    result=subprocess.run(args,cwd=folder)
    assert result.returncode in (0,1)
    rows=list(csv.DictReader((dest/'choices-audit.tsv').open(),delimiter='\t'))
    assert len(rows)==40
    args[args.index('--out')+1]='$WORK/choices-audit.tsv'
    data=dict(pin=os.environ['K_PIN'],inputs=inputs,mutations=rows,command=args,exit=result.returncode)
    (dest/'choices-audit.json').write_text(json.dumps(data,indent=2)+'\n')
    print([r for r in rows if r['result']!='refused'])
