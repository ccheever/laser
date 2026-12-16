"""Wire up only the concrete primitive implementations in the overlay."""
from operations import insert

def install_data(root):
    lib = root/'game/data/src/lib.rs'
    code = insert(lib.read_text(),'pub trait Data: Sized {','''
    #[doc(hidden)]
    fn __look_leaf() -> Option<u32> { None }
    #[doc(hidden)]
    fn __look_word(&self) -> u64 { unreachable!() }
    #[doc(hidden)]
    fn __look_from_word(_v:u64) -> Self { unreachable!() }
    #[doc(hidden)]
    fn __look_layout() -> Option<(u32,bool,usize)> { Some((Self::__look_leaf()?,false,1)) }
    #[doc(hidden)]
    fn __look_words(&self) -> Vec<u64> { vec![self.__look_word()] }
    #[doc(hidden)]
    fn __look_build(words:&[u64]) -> Self { Self::__look_from_word(words[0]) }''')
    for tag,ty in enumerate('bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64'.split()):
        marker=f'    {ty}: {ty}, {ty.capitalize()}'
        assert code.count(marker)==1
        word='*self as u64'
        read=f'v as {ty}'
        if ty=='bool':
            read='v!=0'
        elif ty.startswith('f'):
            word='self.to_bits() as u64'
            read=f'{ty}::from_bits(v as u{ty[1:]})'
        body=f"""
        fn __look_leaf() -> Option<u32> {{ Some({tag}) }}
        fn __look_word(&self) -> u64 {{ {word} }}
        fn __look_from_word(v:u64) -> Self {{ {read} }}
"""
        if ty=='u8':
            code=insert(code,marker+' {',body)
        else:
            assert marker+';' in code
            code=code.replace(marker+';',marker+' {'+body+'    };')
    code=insert(code,'impl<T: Data, const N: usize> Data for [T; N] {','''
    fn __look_layout() -> Option<(u32,bool,usize)> { Some((T::__look_leaf()?,true,N)) }
    fn __look_words(&self) -> Vec<u64> { self.iter().map(T::__look_word).collect() }
    fn __look_build(words:&[u64]) -> Self { std::array::from_fn(|i| T::__look_from_word(words[i])) }''')
    lib.write_text(code)
