"""Add safe conversion hooks in the disposable overlay. Tests stay intact."""

def insert(source, signature, code):
    assert source.count(signature)==1,signature
    return source.replace(signature,signature+'\n'+code)

def mix(element, kind, fields):
    # The trait is Copy without a 'static bound. Use typed conversions,
    # including arrays of arbitrary user-defined Lerp implementations.
    raw='u8' if element=='u8' else 'f32'
    pack=','.join('v'+path for path in fields)
    unpack=' '.join(f'v{path}=row[{i}];' for i,path in enumerate(fields))
    result="out.map(|row| row[0])" if fields==[''] else f"std::array::from_fn(|i|{{ let mut v=a[i]; let row=out[i]; {unpack} v }})"
    call='&mut [], &[], dst, src' if raw=='u8' else 'dst, src, &mut [], &[]'
    return f'''
    fn __track(self, to:Self, t:f32, mix:crate::TrackMix) -> Self {{
        Self::__track_array([self],[to],t,mix)[0]
    }}
    fn __track_array<const N:usize>(a:[Self;N], b:[Self;N], t:f32, mix:crate::TrackMix) -> [Self;N] {{
        let mut out=a.map(|v| [{pack}]);
        let input=b.map(|v| [{pack}]);
        let dst=out.as_flattened_mut();
        let src=input.as_flattened();
        mix({kind}, {call}, t);
        {result}
    }}
'''

def install(root):
    typed(root)
    lib = root/'game/math/src/lib.rs'
    code = insert(lib.read_text(),'pub trait Lerp: Copy {','''
    #[doc(hidden)]
    fn __track(self,to:Self,t:f32,_mix:TrackMix)->Self { self.lerp(to,t) }
    #[doc(hidden)]
    fn __track_array<const N:usize>(a:[Self;N],b:[Self;N],t:f32,mix:TrackMix)->[Self;N] {
        std::array::from_fn(|i| a[i].__track(b[i],t,mix))
    }''')
    code += '\n#[doc(hidden)] pub type TrackMix = fn(u32,&mut [f32],&[f32],&mut [u8],&[u8],f32);\n'
    for tag,ty in enumerate(('f32','u8')):
        code=insert(code,'impl Lerp for '+ty+' {',mix(ty,tag,['']))
    code=insert(code,'impl<T: Lerp, const N: usize> Lerp for [T; N] {','''
    fn __track(self,to:Self,t:f32,mix:TrackMix)->Self { T::__track_array(self,to,t,mix) }''')
    lib.write_text(code)
    vec=lib.with_name('vector.rs')
    code=insert(vec.read_text(),'impl Lerp for $name {','''
        fn __track(self,to:Self,t:f32,mix:crate::TrackMix)->Self {
            let mut out=[$(self.$field),+];
            mix(0,&mut out,&[$(to.$field),+],&mut [],&[],t);
            let mut fields=out.into_iter();
            Self { $($field:fields.next().unwrap()),+ }
        }''')
    xyz=['.x','.y','.z']
    quat=xyz+['.w']
    pose=['.translation'+f for f in xyz]+['.rotation'+f for f in quat]+['.scale'+f for f in xyz]
    code=insert(code,'impl Lerp for Quat {',mix('Quat',2,quat))
    code=insert(code,'impl Lerp for Pose {',mix('Pose',3,pose))
    vec.write_text(code)
    derive=root/'game/derive/src/list.rs'
    code=derive.read_text()
    i=code.index('let ends: &[::exact_game_core::Tick]')
    j=code.index('\n                }',i)
    derive.write_text(code[:i]+'''::exact_game_core::__look_until(true,1,&[#(
                        ::exact_game_core::__LookTrack {
                            start:self.#fields.start.0, ticks:self.#fields.ticks,
                            phase:self.#fields.phase.bits() as u32,
                        }),*])'''+code[j:])

def fields(kind, paths):
    # The element count comes from the concrete type, never from the loan.
    target='bytes' if kind==1 else 'floats'
    pack=','.join('self'+p for p in paths)
    take=' '.join(f'self{p}={target}.next().unwrap();' for p in paths)
    if paths==['']: take='*'+take
    return f'''
    const __LAYOUT:Option<(u32,usize)>=Some(({kind},1));
    fn __lend(self, floats:&mut Vec<f32>, bytes:&mut Vec<u8>) {{
        {target}.extend([{pack}]);
    }}
    fn __take(&mut self, floats:&mut impl Iterator<Item=f32>, bytes:&mut impl Iterator<Item=u8>) {{
        {take}
    }}'''.replace('floats:', '_floats:' if kind==1 else 'floats:').replace('bytes:', 'bytes:' if kind==1 else '_bytes:')

def typed(root):
    lib = root/'game/math/src/lib.rs'
    code = insert(lib.read_text(),'pub trait Lerp: Copy {','''
    #[doc(hidden)]
    const __LAYOUT:Option<(u32,usize)>=None;
    #[doc(hidden)]
    fn __lend(self, _: &mut Vec<f32>, _: &mut Vec<u8>) { unreachable!() }
    #[doc(hidden)]
    fn __take(&mut self, _: &mut impl Iterator<Item=f32>, _: &mut impl Iterator<Item=u8>) { unreachable!() }''')
    for tag,ty in enumerate(('f32','u8')):
        code=insert(code,'impl Lerp for '+ty+' {',fields(tag,['']))
    code=insert(code,'impl<T: Lerp, const N: usize> Lerp for [T; N] {','''
    const __LAYOUT:Option<(u32,usize)>=match T::__LAYOUT {
        Some((kind,n))=>Some((kind,n*N)), None=>None
    };
    fn __lend(self, f:&mut Vec<f32>, b:&mut Vec<u8>) {
        for v in self { v.__lend(f,b); }
    }
    fn __take(&mut self, f:&mut impl Iterator<Item=f32>, b:&mut impl Iterator<Item=u8>) {
        for v in self { v.__take(f,b); }
    }''')
    lib.write_text(code)
    vec=lib.with_name('vector.rs')
    code=insert(vec.read_text(),'impl Lerp for $name {','''
        const __LAYOUT:Option<(u32,usize)>=Some((2+[$(stringify!($field)),+].len() as u32,1));
        fn __lend(self,f:&mut Vec<f32>,_:&mut Vec<u8>) { f.extend([$(self.$field),+]); }
        fn __take(&mut self,f:&mut impl Iterator<Item=f32>,_:&mut impl Iterator<Item=u8>) {
            $(self.$field=f.next().unwrap();)+
        }''')
    xyz=['.x','.y','.z']
    quat=xyz+['.w']
    pose=['.translation'+f for f in xyz]+['.rotation'+f for f in quat]+['.scale'+f for f in xyz]
    code=insert(code,'impl Lerp for Quat {',fields(2,quat))
    vec.write_text(insert(code,'impl Lerp for Pose {',fields(3,pose)))
