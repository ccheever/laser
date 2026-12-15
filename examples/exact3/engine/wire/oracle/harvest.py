import os,re
from pathlib import Path
root=Path(os.environ["LANE_ROOT"])/"rust/engine/wire"
# Preserve all fixture expressions and assertions. Intercept calls at the boundary.
actor=(root/"tests/actor_v2.rs").read_text()
actor=actor[actor.index('#[test]'):].replace('#[test]','')
actor=actor.replace('Envelope::decode(', 'decode_env(').replace('Message::decode(', 'decode_msg(').replace('OwnerLife::decode(', 'owner(')
actor=actor[:actor.index('    let dir =')] + '    decode_env(&rust_env_bytes,&DecodeBudget::default()).unwrap();decode_msg(&rust_msg_bytes,&DecodeBudget::default()).unwrap();\n}\n'
budget=(root/'src/budget.rs').read_text().split('    use super::*;')[1].rsplit('}',1)[0]
budget=budget.replace('#[test]','').replace('CumulativeBudget::sandboxed_widget()', 'Trace::new()')
budget=re.sub(r'budget\.check_(\w+)\(([^)]*)\)',lambda m:f'one(&budget,"{m[1]}",{m[2]}'+('' if ',' in m[2] else ',0')+')',budget)
print(actor,budget)
cases=re.findall(r'fn (\w+)\(\) \{',actor+budget)
assert len(cases)==6,cases
print('fn harvest(){')
for i,c in enumerate(cases):
    print(f'println!("pub fn test_wire_fixture_{i}() -> bool:"); {c}(); println!("\\treturn true");')
print('}')
