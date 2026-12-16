from pathlib import Path
import os,re
src=(Path(os.environ['RUST_TREE'])/'contract/syntax/tests/it/migrate.rs').read_text()
src=src.replace('use contract_syntax::migrate::migrate;', '')
src=(Path(__file__).parent/'harvest.rs').read_text()+'\n'+src
names=re.findall(r'#\[test\]\s*fn (\w+)\(',src)
print(src.replace('#[test]', ''))
print('fn main(){')
for name in names:
    print(f'std::thread::Builder::new().name("{name}".into()).spawn({name}).unwrap().join().unwrap();')
print('}')
