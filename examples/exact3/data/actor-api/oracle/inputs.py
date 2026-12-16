from pathlib import Path
import re,os
def prepare(work,rust):
    s=(rust/'data/actor-api/tests/explorer.rs').read_text()
    names=re.findall('#\\[test\\]\\nfn (\\w+)',s)
    assert len(names)==5
    s=s[s.index('use exact_data'):].replace('#[test]','')
    s+='\npub fn cases(){\n'
    for i,f in enumerate(names[1:]+['extras','edges','reissue_history','audit_paths','door_edges']):
        s+=f'println!("pub fn test_actor_trace_{i}() -> bool:\\n\\tfacets no_gc, fuel\\n\\tvar m: FixedArray[u64, {24576 if i==2 else 1024}]=fixed_new()\\n\\tvar q: FixedArray[u64, 22]=fixed_new()"); {f}(); println!("\\treturn true");\n'
    s+='}\n'
    path=work/'inputs.rs'
    path.write_text(s)
    os.environ['ACTOR_INPUTS']=str(path)
