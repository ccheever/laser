"""Small, independently swept additions to the original projection library."""
import hashlib, json, os, re, shutil, subprocess
from pathlib import Path

def additions():
    return Path('extensions').read_text().split()

def imports():
    return 'from "namespace_rows.lsrk" import CliSymbolBinding, cli_symbol_index_add\n'

def source():
    return ''.join('\n'+Path(name).read_text() for name in additions())

def vectors(work,rust,run,report,trials=1_000_000):
    # Keep all of the option scan and match from the pinned CLI. Only replace
    # the two exit values, discard terminal output and expose the selected args.
    cli=(rust/'contract/cli/src/main.rs').read_text()
    body=cli[cli.index('fn symbols(args:'):].split('    let path = std::path::Path::new(input);')[0]
    body=body.replace('fn symbols(args: &[String]) -> ExitCode','fn verdict(args: &[String]) -> String')
    body=body.replace('ExitCode::SUCCESS','"H".into()').replace('ExitCode::from(2)','"E".into()')
    body=body.replace('eprintln!("{USAGE}");','').replace('println!("{USAGE}");','')
    body+='    let mut reply=format!("{stdin}{editor}{input}");\n    if let Some(s)=name {reply.push(char::from(0));reply.push_str(s);}\n    reply\n}\n'
    common=Path('oracle/generated.rs').read_text()
    compare=common[common.index('fn compare('):common.index('fn main()')]
    src='#[path="abi/symbols.rs"] mod cli_k;\nmod pack;\nuse pack::Pack;\n'+compare+body
    shutil.copyfile('oracle/case-index.json',work/'case-index.json')
    if 'lookup.lsrk' in additions():
        from boundary import function
        text=(rust/'contract/cli/src/symbols.rs').read_text()
        src+='use std::collections::{BTreeMap,BTreeSet};\nuse contract_syntax::Span;\n'
        src+=text[text.index('struct Definition'):text.index('/// A shape')]
        src+="#[derive(Default)] struct Graph {definitions:Vec<Definition>,references:Vec<Reference>,index:BTreeMap<&'static str,BTreeMap<String,Owners>>,ids:BTreeMap<String,Vec<usize>>,ambiguous:BTreeSet<usize>,hidden:Vec<Shadow>}\n"
        partial=(rust/'contract/cli/src/symbols/partial.rs').read_text()
        src+=partial[partial.index('pub(super) struct Shadow'):partial.index('impl Shadow')].replace('pub(super)','')
        src+='impl Shadow {\n'+function(partial,'pub(super) fn hides(').replace('pub(super)','')+'}\n'
        src+='impl Graph {\n'+''.join(function(text,f) for f in ('fn define(','fn unique(','fn refer(','fn id('))+'}\n'
        src+=Path('oracle/adapter/lookup.rs').read_text().split('impl Graph')[0]

    src+=Path('oracle/adapter/message.rs').read_text().split('fn wording(')[0].replace('super::Pack','Pack')
    src+=Path('oracle/adapter/shape_index.rs').read_text().split('impl Graph')[0]
    src+=Path('oracle/adapter/retry.rs').read_text().replace('super::Pack','Pack')
    for f in additions():
        src+=Path('oracle/'+Path(f).stem+'.rs').read_text()+'\n'
    src+='\nfn main(){\n'+''.join(Path(f).stem+'('+str(trials)+');\n' for f in additions())+'}\n'
    (work/'extended.rs').write_text(src)
    run(2,['rustc','@libs.args','-Awarnings','-L','native=.','-lstatic=symbols','extended.rs','-o','extended'])
    cases=[]
    totals={}
    for row in run(2,['./extended']).splitlines():
        if row.startswith('['): cases.append(json.loads(row))
        else:
            name,n=row.split()
            totals[name]=int(n)
    assert {k for k,_,_ in cases}==set(totals) and min(totals.values())>=trials
    report['extended_generated']=totals
    return cases

def mutants(work,cases,report):
    counts=report['mutations']
    saved=Path('oracle/mutations/extended')
    for target in additions()+['namespace_rows.lsrk']:
        name='lookup.lsrk' if target=='namespace_rows.lsrk' else target
        key=Path(name).stem
        site=work/('faults-'+Path(target).stem)
        if site.exists(): shutil.rmtree(site)
        site.mkdir()
        exports=re.findall(r'@export_abi\s+pub fn (cli_\w+)',Path(name).read_text())
        chosen=[row for row in cases if 'cli_'+row[0] in exports]
        assert chosen and set(exports)=={'cli_'+row[0] for row in chosen}
        (site/'cases.json').write_text(json.dumps(chosen))
        for file in [Path('writer.lsrk'),Path(name),Path('../shared.lsrk'),Path('oracle/wasm.js'),
                     Path('oracle/fault.py'),*Path('vendor/base').glob('*.lsrk')]:
            shutil.copyfile(file,site/file.name)
        writer=site/'writer.lsrk'
        writer.write_text(writer.read_text().replace('CliElement, CliSpan, CliShadow','CliSpan'))
        units=['writer.lsrk',name]
        if name=='lookup.lsrk':
            shutil.copyfile('namespace_rows.lsrk',site/'namespace_rows.lsrk')
            (site/'import.lsrk').write_text(imports())
            units.insert(0,'import.lsrk')
        (site/'order').write_text('\n'.join(units)+'\n')
        (site/'exports').write_text('\n'.join(exports))
        (site/'deps.txt').write_text('')
        guards=Path('oracle/'+key+'.js')
        (site/'limits.js').write_text(Path('oracle/wasm.js').read_text()+'\n'+guards.read_text())
        pin=os.environ['K_PIN']
        hashes={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(site.iterdir())}
        tsv=saved/(target+'.tsv')
        sig=saved/(target+'.json')
        cmd=['kmutate',target,'--root','.','--max','40','--jobs','2','--fast','python3 fault.py',
             '--run','node limits.js','--out','results.tsv']
        def fingerprint():
            return dict(pin=pin,files=hashes,command=cmd,result=hashlib.sha256(tsv.read_bytes()).hexdigest())
        if not sig.exists() or not tsv.exists() or json.loads(sig.read_text())!=fingerprint():
            print(*cmd,flush=True)
            # The fast command builds the Wasm used for the follow-up checks.
            subprocess.run(['python3','fault.py'],cwd=site,check=True)
            subprocess.run(['node','limits.js'],cwd=site,check=True)
            proc=subprocess.run(cmd,cwd=site)
            assert proc.returncode in (0,1) and (site/'results.tsv').is_file()
            (site/'results.tsv').replace(tsv)
            sig.write_text(json.dumps(fingerprint(),indent=2)+'\n')
        import csv
        rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
        remaining=[[r['file'],r['line'],r['was'],r['became']] for r in rows if r['result']=='SURVIVED']
        remaining=directed(site,key,target,remaining,report)
        ledger=list(csv.reader(Path('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
        assert rows and all(r['file']==target and r['result'] in ('refused','SURVIVED') for r in rows)
        assert sorted(remaining)==sorted(r[:4] for r in ledger if r[0]==target and r[4]),remaining
        counts['seeded']+=len(rows)
        counts['refused']+=len(rows)-len(remaining)
        counts['equivalent']+=len(remaining)
        report['rungs']['2'].append(dict(command=' '.join(cmd),pin=pin,results=len(rows),survivors=len(remaining),hashes=str(sig)))

def directed(site, key, name, rows, report):
    # Additional boundary tests can only reduce the original survivor set.
    # Rebuild just the original survivors against these extra assertions.
    checks=Path('oracle/'+key+'.boundary.js')
    if not checks.exists(): return rows
    (site/'extra.js').write_text((site/'limits.js').read_text()+'\n'+checks.read_text())
    cache=Path('oracle/mutations/extended')/(name+'.directed.json')
    scope=hashlib.sha256((site/'extra.js').read_bytes()+cache.with_name(name+'.json').read_bytes()+Path(__file__).read_bytes()).hexdigest()
    if cache.is_file() and json.loads(cache.read_text())['scope']==scope:
        item=json.loads(cache.read_text())
        assert item['tested']==rows
        report['rungs']['2'].append(item)
        return item['remaining']
    build=['python3','fault.py']
    test=['node','extra.js']
    subprocess.run(build,cwd=site,check=True)
    subprocess.run(test,cwd=site,check=True)
    alive=[]
    path=site/name
    original=path.read_text()
    for row in rows:
        _,number,old,new=row
        source=original.splitlines(keepends=True)
        at=int(number)-1
        assert old in source[at]
        source[at]=source[at].replace(old,new,1)
        path.write_text(''.join(source))
        try:
            subprocess.run(build,cwd=site,check=True)
            trial=subprocess.run(test,cwd=site,capture_output=True,text=True)
            if trial.returncode==0: alive.append(row)
            else: assert 'AssertionError' in trial.stderr,trial.stderr
        finally:
            path.write_text(original)
    item=dict(scope=scope,command='python3 fault.py then node extra.js',file=name,
        extra_sha256=hashlib.sha256((site/'extra.js').read_bytes()).hexdigest(),tested=rows,remaining=alive)
    cache.write_text(json.dumps(item,indent=2)+'\n')
    report['rungs']['2'].append(item)
    return alive
