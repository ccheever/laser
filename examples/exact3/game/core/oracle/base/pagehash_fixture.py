"""Extract the registered callback implementations without their surrounding simulations."""
from pathlib import Path
import os

tests = Path(os.environ["RUST_TREE"])/"game/core/tests"
paged = (tests/"paged.rs").read_text()
values = paged[paged.index('#[derive('):paged.index('struct Game;')]
value = (tests/"paged/registration.rs").read_text()
small = value[value.index('#[derive('):value.index('struct Registered<')].replace('crate::Data', 'Data')
decl = (tests/"declarations.rs").read_text()
nested = decl[decl.rindex('#[derive(', 0, decl.index('struct Inner {')):decl.index('struct Shapes<')]
Path('pagehash_def.rs').write_text(values + '\nmod scalar {\nuse super::*;\n' +
    small.replace('struct Value(u32);','pub struct Value(pub u32);') +
    '}\nmod record {\nuse super::*;\n' + nested +
    'pub fn value(i: u32) -> impl PagedResource { ResourceNested(Nested { maybe: (i&1==0).then_some(Inner {hp:i}), choice: match i%4 {0=>Choice::Named{hp:i}, 1=>Choice::Other{armor:i}, 2=>Choice::Tuple(i), _=>Choice::Empty} }) }\n}\n')
