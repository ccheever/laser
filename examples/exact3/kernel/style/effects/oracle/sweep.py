"""Build the file-specific replay once, splice in each kmutate copy."""
import os,re,sys,subprocess
from pathlib import Path

def joined(unit):
    return re.sub('^from .* import .*$','',unit.read_text(),flags=re.M).strip()


def replay(unit):
    import run as group
    from focus import focus
    body=group.code()
    cases=group.tests()
    kind=unit.stem
    marker='\n// End of focused source.\n'
    if kind not in ('dispatch','layers') and (group.here/unit.name).exists():
        cases=(group.here/unit.name).read_text()
        # Keep the entire mutated file, including its leading comments.
        return focus(body,joined(unit)+'\n',cases)+'\n'+cases
    if kind in ('paint','space','border','backdrop','dispatch','layers'):
        # The dispatcher chooses the relevant Rust records at run time.
        # Drop unrelated paths here so a single mutation needs a smaller build.
        cases=(group.here/'replay.lsrk').read_text()
        test=cases.index('@export_abi\nfn test_ks_fx_slices')
        cases=cases[:test]
        a=cases.index('\t\tif m<=9:')
        b=cases.index('\t\ti+=20',a)
        if kind=='layers':
            cases=cases[:a]+'''\t\tif not ks_fx_check_layers(kind: m-10,s:,r: body.tail(a+b).take(c),w:): return false
'''+cases[b:]+'\n'+(group.here/'layers.lsrk').read_text()
            modes=range(11,15)
        elif kind=='paint':
            cases=cases[:a]+'''\t\tif not ks_fx_check_paint(kind: m-10,s:,t:,r: body.tail(a+b).take(c),w:): return false
'''+cases[b:]
            modes=range(11,15)
        elif kind=='border':
            cases=cases[:a]+'''\t\tif not ks_fx_check_border(m:,w:): return false
'''+cases[b:]
            modes=range(15,18)
        else:
            cases=cases[:a]+'''\t\tif not ks_fx_check_style(m:,s:,t:,w:): return false
'''+cases[b:]
            modes=[1,2,3,4,5,6,8] if kind in ('space','dispatch') else [7,9]
        cases+='\n'+(group.here/'dispatch.lsrk').read_text()
        vectors=[bytes.fromhex(line.split()[1]) for line in (group.here/'vectors.txt').read_text().splitlines()]
        vectors=[row for row in vectors if row[0] in modes]
        for i in range(0,len(vectors),24):
            word=''.join('\\x%02x'%c for c in b''.join(vectors[i:i+24]))
            cases+=f'\n@export_abi\nfn test_ks_effects_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_effects(b"{word}")\n'
        # Keep all misuse and boundary tests in the full replay.
        marker='\n// Tests.\n'
        wanted=' '.join(re.findall(r'fn (test_ks_effects_\d+)',cases))+' '+unit.read_text()
        if kind in ('dispatch','layers'):
            wanted+=' '+' '.join(re.findall(r'fn (test_ks_fx_\w+)',(group.here/unit.name).read_text()))
        combined=focus(body+cases+marker,marker,wanted)
        # Focus can omit the comment immediately before the first
        # declaration. Keep that comment with the file for splicing.
        original=joined(unit)
        core=original[original.index('@export_abi'):] if kind=='dispatch' else original
        if original not in combined and combined.count(core)==1:
            combined=combined.replace(core,original)
        return combined
    return body+'\n'+cases

def main():
    if 'KMUTATE_ROOT' in os.environ:
        dest=Path(os.environ['KMUTATE_ROOT'])
        test=dest/'mutant.lsrk'
        template=Path(os.environ[sys.argv[2]]).read_text()
        test.write_text(template.replace('// MUTATED FILE',joined(Path(sys.argv[1]))))
        os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(test),'--json'])
    import run as group
    os.chdir(group.root)
    for name in sys.argv[1:]:
        unit=group.here.parent/name
        text=joined(unit)
        binary=replay(unit)
        if text not in binary:
            binary=group.code()+'\n'+group.tests()
        assert binary.count(text)==1,name
        template=Path(os.environ['TMPDIR'])/(name+'.template')
        template.write_text(binary.replace(text,'// MUTATED FILE'))
        full=template.with_suffix('.full')
        from focus import focus
        fixture=group.tests()
        all_src=focus(group.code(),text+'\n',fixture)+'\n'+fixture
        assert all_src.count(text)==1
        full.write_text(all_src.replace(text,'// MUTATED FILE'))
        template.with_suffix('.tsv').unlink(missing_ok=True)
        result=subprocess.run(['kmutate',str(unit),'--root',str(unit.parent),'--jobs','2','--max','40',
                        '--fast',f'python3 -B oracle/sweep.py {name} KS_TEMPLATE',
                        '--run',f'python3 -B oracle/sweep.py {name} KS_FULL',
                        '--out',str(template.with_suffix('.tsv'))],
                       env=dict(os.environ,KS_TEMPLATE=str(template),KS_FULL=str(full)))
        assert result.returncode in (0,1) and template.with_suffix('.tsv').is_file(),name
if __name__=='__main__':main()
