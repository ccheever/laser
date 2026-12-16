"""Reproduce the independent audit faults against paired Rust answers."""
from check import *
from harvest import packets
from mutate import focus

# Each probe has an input at the fault and a neighboring input with the
# opposite outcome. Run the same cases in the baseline and each mutant.
changes=[
    ('m4',1,'c>=127 and c<=159','c>=128 and c<=159',b'menu(\x7f)',b'menu(~)'),
    ('m6',3,'0..<blocked.len:', '0..<blocked.len-1:',b'close-window=Meta+`',b'close-window=Meta+]'),
    ('a2',3,'key.len<=3 and key[1]', 'key.len<=4 and key[1]',b'close-window=Meta+F123',b'close-window=Meta+F12'),
    ('a4',3,'mods==0 or mods==1 or mods==2', 'mods==0 or mods==1',b'close-window=Meta+Alt+Space',b'close-window=Meta+Shift+Space'),
    ('m12',15,'|min-width|min-height"', '|min-width"',b'min-height',b'max-height'),
    ('a6',27,'if n==3.0: return 3','if n>=3.0 and n<4.0: return 3',b'3.5',b'3'),
    ('m16',35,'close|show-modal|show-popover|toggle-popover"', 'close|show-modal|show-popover"',b'toggle-popover',b'hide-popover'),
]

kinds='text|email|password|search|tel|url|number'
for kind in kinds.split('|'):
    key='a12' if kind=='number' else 'a12_'+kind
    rest='|'.join(t for t in kinds.split('|') if t!=kind)
    changes.append((key,26,kinds,rest,kind.encode(),(kind+'x').encode()))
changes.sort(key=lambda c:c[1])

def audit_faults(code,extra):
    rows=collections.defaultdict(list)
    for line in extra.splitlines():
        op,packet,answer=line.split('\t')
        if int(op) in (1,3,15,26,27,35):
            rows[int(op)].append((bytes.fromhex(packet),answer,line))
    selected=[]
    for key,op,_,_,first,second in changes:
        for index,word in enumerate([first,second]):
            atom=len(word).to_bytes(4,'little')+word
            candidates=[(q,a,line) for q,a,line in rows[op] if atom in q
                        and (op!=15 or q[9:15]==b'button')
                        and (op!=3 or q[4]==1)
                        and (op!=26 or (b'input' in q and b'type' in q and b'appearance' not in q))
                        and (op!=27 or (b'heading' in q and b'aria-level' in q and b'font' not in q))
                        and (op!=35 or (b'commandfor' in q and b'text' in q))]
            q,answer,line=min(candidates,key=lambda row:len(row[0]))
            if op==26:
                assert answer==['01','02'][index],(key,word,answer)
            elif op==27:
                assert bytes.fromhex(answer)[1]==[2,3][index],(key,word,answer)
            else:
                assert bool(answer)==((op in (1,3)) != bool(index)),(key,word,answer)
            selected.append(line)
    suite=(here/'replay.lsrk').read_text()+packets('\n'.join(selected),1)
    names=re.findall(r'^pub fn (test_cl_controls_op_\w+)\(',suite,re.M)
    assert len(names)==len(selected)<=32
    suite+='\npub fn main() -> u32:\n  facets no_gc, fuel\n  var mismatches: u32=0\n'
    suite+=''.join(f'  if not {n}(): mismatches+={1<<i}\n' for i,n in enumerate(names))
    suite+='  return mismatches\n'
    focused=focus(code+suite,{op for _,op,*_ in changes})
    focused=re.sub(r'^from .* import ClProfile\n','',focused,flags=re.M)
    def execute(key,source):
        filename='audit_'+key+'.lsrk'
        (work/filename).write_text(source)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        return int(run('audit_'+key,laser,'run',filename,'--entry','main').strip())
    assert execute('baseline',focused)==0
    refused=[]
    for i,(key,op,before,after,_,_) in enumerate(changes):
        assert focused.count(before)==1,(key,before)
        mask=execute(key,focused.replace(before,after))
        assert mask==1<<(2*i),(key,mask)
        refused.append(key)
    return dict(paired_vectors=len(selected),refused=refused)

if __name__=='__main__': print(audit_faults(program(),(here/'vectors.tsv').read_text()))
