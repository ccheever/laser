"""Run independent, named implementation mutations in a single test build.
Copy the affected function and any path back to a test. Original tests are
kept intact so a failed control or unrelated compile error cannot count.
"""
from pathlib import Path
import re
import sys
import subprocess

text=Path('replay.lsrk').read_text()
seeds=[
    ('fragmenttext','size: f.text_len','size: 0'),
    ('transfer','return converted.written','return 0'),
    ('savehook','word: words[i]): return 4294967295','word: 0): return 4294967295'),
    ('loadhook','word: candidate.at(slot).value','word: 0'),
    ('probetick','word: ticks.at(0)','word: 0'),
    ('journal','let word=values.at(installed.start+run.first+i).low','let word=values.at(installed.start+run.first+i).high'),
    ('wireplan','planned: plan.written','planned: 0'),
    ('typednumber','edit dst:, bits: e.bits)','edit dst:, bits: 0)'),
    ('gamehz','if hz!=reg.hz or page_rows!=reg.page_rows','if hz==reg.hz or page_rows!=reg.page_rows'),
    ('membership','body: 3, limit: dst.len','body: 1, limit: dst.len'),
    ('scalarbits','bits: r.ty, code: r.code','bits: 0, code: r.code'),
    ('tickword','tick: item.tick)','tick: 0)'),
    ('heldview','value: item.view)','value: 0)'),
    ('currentword','state.current.value=gc_saves_word(current)','state.current.value=gc_saves_word(setup)'),
    ('queuedpause','if row.paused: flags[i]=1','if not row.paused: flags[i]=1'),
    ('liveempty','if cell.claims==0:\n\t\tdst', 'if cell.size==0:\n\t\tdst'),
    ('badmarker','if src[0]>1: return 3','if src[0]>1: return 2'),
    ('description','nodes[pos+3]=as_u64(row.tag)','nodes[pos+3]=0'),
    ('orderpart','entries[3*i]=row.id','entries[3*i]=row.digest'),
    ('binding','if not known: return i','if false: return i'),
    ('computed','rows[i].supplied==0','rows[i].supplied!=0'),
    ('omitbyte',r'src: b"\x00", text: false)',r'src: b"\x01", text: false)'),
    ('overflow','if index==4294967295: return GcSavesRestore','if false: return GcSavesRestore'),
    ('wrapping','if index==4294967295: return GcSavesRestore(action: 10, index: index)\n\t\tnext=action\n\t\ti=index+1','next=action\n\t\ti=index+%1'),
    ('head','v<3 or v>5','v<4 or v>5'),
    ('storage','storage==0 or storage==2','storage==0 or storage==3'),
    ('order','not scan and previous>id','not scan and previous<id'),
    ('content','storage==1 and n!=0','storage==1 and n==0'),
    ('pending','if status!=0: return gc_saves_input_error(p:, src: pending','if status==0: return gc_saves_input_error(p:, src: pending'),
    ('cataloggate','if status!=0: return gc_saves_input_error(p:, src: pending','if false: return gc_saves_input_error(p:, src: pending'),
    ('route','if invalid or paths.len%2!=0','if not invalid or paths.len%2!=0'),
    ('refusal','held save identity ','bad save identity '),
    ('outcome','if counters[i]!=0','if counters[i]==0'),
    ('writer','src: b"EXACT3GS"','src: b"EXACT3GT"'),
    ('hash','word: emitted, rounds: 1','word: 0, rounds: 1'),
    ('plan','if kind==2 and content: continue','if kind==1 and content: continue'),
    ('classes','if slot==m: return GcSavesAdmission','if slot!=m: return GcSavesAdmission'),
    ('legacy','if current.status!=0: return current.status','if true: return current.status'),
    ('frame','if r.code!=0: return gc_saves_decode(p:, r:)\n\t\tlet storage=','if false: return gc_saves_decode(p:, r:)\n\t\tlet storage='),
    ('wire','if reader.error!=0: return reader.error','if false: return reader.error'),
    ('normalize','if current.status!=0: return current.status','if false: return current.status'),
    ('conflict','if edges.len%4!=0 or paths.len%2!=0 or not gc_saves_same(a: current_logic, b: current_content, x: build_logic, y: build_content):','if false:'),
    ('capacity','if n>dst.len: return GD_NONE\n\tlet b=gd_decimal','if false: return GD_NONE\n\tlet b=gd_decimal'),
    ('binary','let count=gd_blob(edit r:, src: caps, text: false)','let count=gd_blob(edit r:, src: caps, text: true)'),
    ('truncated','if r.code!=0: return invalid\n\t\tif count==0','if false: return invalid\n\t\tif count==0'),
    ('shortcap','if r.code!=0: return gc_lz_invalid(r.at)\n\t\tif bytes==0','if false: return gc_lz_invalid(r.at)\n\t\tif bytes==0'),
    ('removal','if not scan: return gd_removed_fields','if scan: return gd_removed_fields'),
    ('nested','if not optional: return 1','if optional: return 1'),
    ('record','if any: rows[6*at+4]+=1','if not any: rows[6*at+4]+=2'),
    ('change','if not compatible or before.len!=after.len','if compatible or before.len!=after.len'),
    ('policy','return saved==current or skip','return saved!=current or skip'),
    ('slot','if ids[i]==id: return i','if ids[i]!=id: return i'),
    ('rate','return saved==current\n','return saved!=current\n'),
]
# Select one or more tests known to exercise each decision.
cases=dict(fragmenttext=['fragment'],transfer=['convert'],savehook=['hooks'],loadhook=['hooks'],probetick=['hooks'],journal=['column'],wireplan=['wire'],typednumber=['wire'],gamehz=['registered'],membership=['members'],scalarbits=['scalar'],tickword=['directories'],heldview=['directory_errors'],currentword=['words'],queuedpause=['queue'],liveempty=['value'],badmarker=['unpack'],description=['description'],orderpart=['arrange'],binding=['bind'],computed=['initialisers'],omitbyte=['omitted_resource'],overflow=['restore_limit'],wrapping=['restore_limit'],head=['head_50'],storage=['case_0'],order=['case_0','case_19','case_20'],
           content=['case_30','case_31','case_32'],pending=['case_0'],cataloggate=['catalog_pending'],route=['route_0'],
           refusal=['refusal_102'],outcome=['outcome_counters'],writer=['write_0'],
           hash=['digest_0'],plan=['plan_steps'],classes=['resource_classes'],legacy=['legacy_input'],
           frame=['case_17'],wire=['legacy_input'],normalize=['legacy_input'],conflict=['conflicting_target'],
           capacity=['refusal_capacity'],binary=['digest_caps_0'],truncated=['digest_caps_2'],
           shortcap=['write_caps_2'],removal=['work_7_false'],nested=['nested_fields'],record=['defaults'],
           change=['plan_modes'],policy=['resource_classes'],slot=['slots'],rate=['slots'])
blocks={m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*',text,re.M)}
program=[text]
# Inspection and catalog both validate pending input independently.
targets={'pending':'gc_saves_inspect','cataloggate':'gc_saves_catalog'}
for key,before,after in seeds:
    fn,=[name for name,src in blocks.items() if before in src and not name.startswith('test_')
         and targets.get(key,name)==name]
    renamed={fn:'gc_saves_bad_'+key+'_'+fn}
    seen=set()
    def copy(name):
        if name in seen: return
        seen.add(name)
        src=blocks[name]
        for called in re.findall(r'\b(\w+)\(',src.split('\n',1)[1]):
            if called in blocks and called not in renamed:
                copy(called)
        if name!=fn and not any(re.search(r'\b'+n+r'\(',src) for n in renamed): return
        renamed[name]=('test_gc_saves_bad_' if name.startswith('test_') else 'gc_saves_bad_')+key+'_'+name
        if name==fn: src=src.replace(before,after)
        program.append(re.sub(r'\b\w+\b',lambda m:renamed.get(m[0],m[0]),src))
    copy(fn)
    for name in cases[key]:
        copy('test_gc_saves_'+name)
Path('mutant.lsrk').write_text('\n'.join(program))
proc=subprocess.run([sys.argv[1],'test','mutant.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
Path('mutant.log').write_text(proc.stdout)
assert proc.returncode!=0
fails=re.findall(r'FAIL (test_\w+):',proc.stdout)
assert all(f.startswith('test_gc_saves_bad_') for f in fails)
for key,_,_ in seeds:
    assert any(f.startswith('test_gc_saves_bad_'+key+'_') for f in fails), (key, proc.stdout[-512:])
Path('seed-names').write_text(''.join(key+'\n' for key,_,_ in seeds))
print(len(seeds))
