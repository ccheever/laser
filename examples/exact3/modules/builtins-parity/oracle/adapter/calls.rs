// Scratch integration tests only. Arm after setup and consume exactly one
// successful ABI return on the current test thread.
use super::*;
std::thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
pub fn hit(name: &'static str) -> bool {
    WATCH.with(|w| {
        if w.get() != Some(name) {
            return false;
        }
        w.set(None);
        true
    })
}
fn probe<T: std::fmt::Debug + PartialEq>(name: &'static str, run: impl Fn(&dyn Fn()) -> T) {
    let ordinary = run(&|| {});
    let changed = run(&|| WATCH.with(|w| w.set(Some(name))));
    assert!(WATCH.with(|w| w.get().is_none()), "missing K call {}", name);
    assert_ne!(ordinary, changed, "ignored K result {}", name);
}
macro_rules! check {
    ($test:ident,$name:literal,$expr:expr) => {
        #[test]
        fn $test() {
            probe($name, |arm| {
                arm();
                $expr
            })
        }
    };
}
fn session() -> WakeLockSession {
    WakeLockSession::new(WakeLockBackend::AppleIdleTimer)
}
check!(
    open,
    "bi_scheme",
    dispatch_open_url("a:b", &["a".into()].into(), |_| Ok(()))
);
check!(
    share,
    "bi_share",
    validate_share_payload(&SharePayload {
        title: None,
        text: Some("x".into()),
        url: None,
        png_bytes: None
    })
);
check!(new, "bi_wake", session().backend());
macro_rules! op {
    ($name:ident $(,$arg:expr)?) => {
        #[test] fn $name(){
            probe("bi_wake",|arm|{
                #[allow(unused_mut)]
                let mut s=session();
                arm();
                s.$name($($arg)?)
            })
        }
    }
}
op!(backend);
op!(is_os_lock_active);
check!(acquire, "bi_acquire", session().acquire());
check!(rehash, "bi_retry", session().acquire());
check!(
    completion,
    "bi_complete",
    dispatch_open_url("a:b", &["a".into()].into(), |_| Err("no".into()))
);
fn short_payload() -> Result<SharePayload, serde::de::value::Error> {
    let seq = serde::de::value::SeqDeserializer::new(std::iter::empty::<()>());
    serde::Deserialize::deserialize(seq)
}
check!(sequence, "bi_transfer", short_payload());
check!(
    expectation,
    "bi_expected",
    short_payload().unwrap_err().to_string()
);
op!(release, 1);
#[test]
fn destroy() {
    probe("bi_wake", |arm| {
        let mut s = session();
        arm();
        s.destroy();
        s.acquire()
    })
}

fn duplicate_payload() -> bool {
    let pairs = [("title", ()), ("title", ())];
    let map =
        serde::de::value::MapDeserializer::<_, serde::de::value::Error>::new(pairs.into_iter());
    <SharePayload as serde::Deserialize>::deserialize(map).is_ok()
}
check!(field_name, "bi_field_index", duplicate_payload());
check!(duplicate_field, "bi_field_step", duplicate_payload());
check!(
    wake_label,
    "bi_parse_backend",
    <WakeLockBackend as serde::Deserialize>::deserialize(serde::de::value::StrDeserializer::<
        serde::de::value::Error,
    >::new("apple-idle-timer"))
    .unwrap()
);

// Observe the actual static tokens requested from a foreign serializer.
// The crate has no dependency on serde_json.
type Tokens = Vec<&'static str>;
type Error = serde::de::value::Error;
type Unsupported = serde::ser::Impossible<Tokens, Error>;
struct Sink(Tokens);
macro_rules! unused {
    ($($method:ident($($t:ty),*) -> $result:ty;)+) => {
        $(fn $method(self,$(_: $t),*)->Result<$result,Error> { unreachable!() })+
    }
}
impl serde::Serializer for Sink {
    type Ok = Tokens;
    type Error = Error;
    type SerializeSeq = Unsupported;
    type SerializeTuple = Unsupported;
    type SerializeTupleStruct = Unsupported;
    type SerializeTupleVariant = Unsupported;
    type SerializeMap = Unsupported;
    type SerializeStruct = Self;
    type SerializeStructVariant = Unsupported;
    fn serialize_unit_variant(
        self,
        _: &'static str,
        _: u32,
        token: &'static str,
    ) -> Result<Tokens, Error> {
        Ok(vec![token])
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, Error> {
        Ok(self)
    }
    fn serialize_some<T: ?Sized + serde::Serialize>(self, _: &T) -> Result<Tokens, Error> {
        unreachable!()
    }
    fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(
        self,
        _: &'static str,
        _: &T,
    ) -> Result<Tokens, Error> {
        unreachable!()
    }
    fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<Tokens, Error> {
        unreachable!()
    }
    unused! {
        serialize_bool(bool)->Tokens;
        serialize_u8(u8)->Tokens;
        serialize_u16(u16)->Tokens;
        serialize_u32(u32)->Tokens;
        serialize_u64(u64)->Tokens;
        serialize_i8(i8)->Tokens;
        serialize_i16(i16)->Tokens;
        serialize_i32(i32)->Tokens;
        serialize_i64(i64)->Tokens;
        serialize_f32(f32)->Tokens;
        serialize_f64(f64)->Tokens;
        serialize_char(char)->Tokens;
        serialize_str(&str)->Tokens;
        serialize_bytes(&[u8])->Tokens;
        serialize_none()->Tokens;
        serialize_unit()->Tokens;
        serialize_unit_struct(&'static str)->Tokens;
        serialize_seq(Option<usize>)->Unsupported;
        serialize_tuple(usize)->Unsupported;
        serialize_tuple_struct(&'static str,usize)->Unsupported;
        serialize_tuple_variant(&'static str,u32,&'static str,usize)->Unsupported;
        serialize_map(Option<usize>)->Unsupported;
        serialize_struct_variant(&'static str,u32,&'static str,usize)->Unsupported;
    }
}
impl serde::ser::SerializeStruct for Sink {
    type Ok = Tokens;
    type Error = Error;
    fn serialize_field<T: ?Sized + serde::Serialize>(
        &mut self,
        key: &'static str,
        _: &T,
    ) -> Result<(), Error> {
        self.0.push(key);
        Ok(())
    }
    fn end(self) -> Result<Tokens, Error> {
        Ok(self.0)
    }
}
check!(
    backend_output,
    "bi_variant",
    serde::Serialize::serialize(&WakeLockBackend::AppleIdleTimer, Sink(vec![])).unwrap()
);
check!(
    payload_output,
    "bi_transfer",
    serde::Serialize::serialize(
        &SharePayload {
            title: None,
            text: None,
            url: None,
            png_bytes: None
        },
        Sink(vec![])
    )
    .unwrap()
);

check!(
    grant,
    "bi_grant",
    dispatch_open_url("a:b", &["a".into()].into(), |_| Ok(()))
);
check!(
    text_window,
    "bi_text_window",
    validate_share_payload(&SharePayload {
        title: None,
        text: Some("nonempty".into()),
        url: None,
        png_bytes: None
    })
);
check!(active_pages, "bi_active", session().is_os_lock_active());
