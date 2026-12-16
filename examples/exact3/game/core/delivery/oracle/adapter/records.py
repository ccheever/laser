"""Only the three canonical delivery derives opt in to the shared codec.

Keep static About and slot tables, evolved wire plans and fault injection in the original
derive. Leave the ordinary Data derive and every other type untouched.
"""
from pathlib import Path
import sys

game = Path(sys.argv[1]) / 'integrated/game'


def change(path, old, new):
    p = game / path
    text = p.read_text()
    assert text.count(old) == 1, old
    p.write_text(text.replace(old, new))


marker = 'pub fn derive(input: TokenStream) -> Result<TokenStream> {'
change('derive/src/data.rs', marker, marker + '''
    for_outbox(input, false)
}

pub fn for_outbox(input: TokenStream, delivery: bool) -> Result<TokenStream> {''')
marker = '    let (inline, checks) = (&p.inline, &p.checks);'
change('derive/src/data.rs', marker, '''
    let (shape, skip) = if delivery {
        let tag = match ty.to_string().as_str() {
            "Message" => 12u32, "CueKey" => 13, "Cue" => 14,
            _ => return Err(Error::new(ty.span(), "unknown outbox declaration")),
        };
        (quote!(delivery_shape(#tag)), quote! {
            if r.delivery_canonical() {
                return registered_skip(#tag, r);
            }
            #skip
        })
    } else { (shape, skip) };
    let (encode, decode) = if delivery {
        (quote!(self.delivery_encode(w)), quote! {
            if r.delivery_canonical() {
                return Self::delivery_decode(r);
            }
            #decode
        })
    } else { (encode, decode) };
''' + marker)
with (game / 'derive/src/lib.rs').open('a') as f:
    f.write('''
#[proc_macro_derive(DeliveryData, attributes(data, hint))]
pub fn delivery_data(input: TokenStream) -> TokenStream {
    data::for_outbox(input.into(), true)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}
''')

marker = "impl<'a> Reader<'a> {"
change('data/src/codec.rs', marker, marker + '''
    #[doc(hidden)]
    pub fn delivery_canonical(&self) -> bool {
        !self.evolves() && self.fault() == CodecFault::None
    }
    #[doc(hidden)]
    pub fn delivery_input(&self) -> &'a [u8] { self.bytes }
    #[doc(hidden)]
    pub fn delivery_seek(&mut self, pos: usize) { self.seek(pos); }
''')

# Closed leaves may consume the complete payload in K. A game-defined
# Data implementation need not have a usable shape or a 'static lifetime.
method = '''fn delivery_leaf(payload: &[u8], read: fn(u32, &[u8]) -> Result<(u64, &str), DecodeError>)
        -> Option<Result<Self, DecodeError>>'''
marker = 'pub trait Data: Sized {'
change('data/src/lib.rs', marker, marker + '\n    #[doc(hidden)]\n    ' +
       method.replace('payload:', '_payload:').replace('read:', '_read:') + ' { None }')
marker = '        impl Data for $ty {'
change('data/src/lib.rs', marker, marker + '\n            ' + method + ''' {
                Some(leaf!(project $put, read, payload))
            }
''')
marker = 'macro_rules! leaf {'
rules = []
for tag, kind in enumerate('bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64'.split()):
    cast = {'bool':'bits != 0', 'f32':'f32::from_bits(bits as u32)',
            'f64':'f64::from_bits(bits)'}.get(kind, 'bits as ' + kind)
    rules.append(f'    (project {kind}, $f:ident, $p:ident) => {{ $f({tag}, $p).map(|(bits, _)| {cast}) }};')
change('data/src/lib.rs', marker, marker + '\n' + '\n'.join(rules))
marker = 'impl Data for String {'
change('data/src/lib.rs', marker, marker + '\n    ' + method + ''' {
        Some(read(11, payload).map(|(_, text)| text.to_owned()))
    }
''')

# Only the named Custom caller opts in. No type test, shape, encoder or
# extra lifetime bound is required of open Data implementations.
marker = 'pub trait Data: Sized {'
change('data/src/lib.rs', marker, marker + '''
    #[doc(hidden)]
    fn delivery_custom(
        _payload: &[u8],
        _read: fn(&[u8]) -> Result<(u8, i32, Vec<u8>, String), DecodeError>,
    ) -> Option<Result<Self, DecodeError>> { None }
''')
