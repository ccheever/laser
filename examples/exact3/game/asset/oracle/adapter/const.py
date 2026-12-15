"""Keep original compile-time declarations while redirecting runtime calls."""
def dispatch(src):
    # Rust constant evaluation cannot invoke native symbols. Only the const
    # arm evaluates the original expressions. The runtime arm always calls K.
    src=src.replace('#![forbid(unsafe_code)]','''#![forbid(unsafe_code)]
#![feature(core_intrinsics,const_eval_select,cfg_overflow_checks)]
#![allow(internal_features)]''')
    src=src.replace('components, ', '').replace('pub use exact_game_derive::assets;', 'pub use ga_assets::assets;\nextern crate ga_assets;')
    src=src[:src.index('components! {')]+src[src.index('/// A picture: the hash'):]
    src=src[:src.index("/// Adds this crate's list")]
    src=src.replace('fnv1a(path.as_bytes())','handle_id(path)')
    src=src.replace('name as u32 & !NAMED','''const fn constant(name:u64)->u32{name as u32 & !NAMED}
    fn runtime(name:u64)->u32{k::ga_key(name).unwrap()}
    std::intrinsics::const_eval_select((name,),constant,runtime)''')
    src=src.replace('NAMED | self.key','''const fn constant(key:u32)->u32{NAMED | key}
        fn runtime(key:u32)->u32{k::ga_frame(key).unwrap()}
        std::intrinsics::const_eval_select((self.key,),constant,runtime)''')
    start=src.index('        let bytes = path.as_bytes();')
    end=src.index('\n    }',start)
    src=src[:start]+'''        const fn constant(path:&str)->Rectangle{
'''+src[start:end]+'''
        }
        fn runtime(path:&str)->Rectangle{
            let mut v=[0;2];
            assert!(k::ga_rectangle(path.as_bytes(),&mut v).unwrap()==0,"a rectangle is written `<picture path>#<name>`");
            Rectangle{picture:Picture(v[0]),key:v[1] as _}
        }
        std::intrinsics::const_eval_select((path,),constant,runtime)'''+src[end:]
    return src+'''
const fn handle_id(path:&str)->u64{
    const fn constant(path:&str)->u64{fnv1a(path.as_bytes())}
    fn runtime(path:&str)->u64{k::ga_named(path.as_bytes()).unwrap()}
    std::intrinsics::const_eval_select((path,),constant,runtime)
}
'''

def const_methods(original,bridge):
    """Dual entry for each original const method. Runtime is the ABI bridge."""
    import re
    methods=re.compile(r'(?ms)^    pub const fn (\w+)\((.*?)\)([^\n]*?) \{\n.*?^    \}')
    for m in methods.finditer(original):
        name,args,ret=m.groups()
        actual=', '.join(a.split(':')[0] for a in args.split(', '))
        ct=m[0].replace('pub const fn '+name,'const fn ct_'+name)
        runtime='    pub fn '+name+'('
        assert bridge.count(runtime)==1,name
        call=f"""    pub const fn {name}({args}){ret} {{
        std::intrinsics::const_eval_select(({actual},),Self::ct_{name},Self::runtime_{name})
    }}
"""
        bridge=bridge.replace(runtime,ct+'\n'+call+'    fn runtime_'+name+'(')
    return bridge
