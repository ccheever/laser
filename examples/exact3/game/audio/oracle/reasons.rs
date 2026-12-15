#![allow(dead_code)]
mod refusal;
use exact_game_core::data::refusal::Argument;
use refusal::*;
fn literal(data: &[u8]) -> String {
    let mut s = String::from("b\"");
    for byte in data {
        s += &format!("\\x{byte:02x}")
    }
    s.push('"');
    s
}
fn emit(value: Refused) {
    let mut receipt = Receipt::default();
    receipt.write(&value);
    let code = &value.code()[2..];
    let args = value.data().arguments;
    let mut text = "";
    println!("@export_abi\npub fn test_ga_code_{code}() -> bool:\n\tfacets no_gc, fuel\n\tvar a: FixedArray[u64,4]=fixed_new()\n\tvar buf: FixedArray[u8,512]=fixed_new()");
    println!("\tif ga_arity({code})!={}: return false", args.len());
    for (i, arg) in args.into_iter().enumerate() {
        let (tag, x) = match arg {
            Argument::Unsigned(x) => (1, x),
            Argument::Float(x) => (2, x as u64),
            Argument::Text(s) => {
                text = s;
                (3, 0)
            }
            _ => unreachable!(),
        };
        println!("\tif ga_argument(code: {code}, i: {i})!={tag}: return false\n\ta[{i}]={x}");
    }
    let message = value.to_string();
    for (call, data) in [
        ("receipt", receipt.bytes.as_slice()),
        ("display", message.as_bytes()),
    ] {
        let bytes = literal(data);
        let n = data.len();
        println!("\tlet {call}_bytes={bytes}\n\tif ga_{call}(code: {code}, args: a.as_slice(), why: 0, nested: a.as_slice(), text: {}, edit dst: buf.as_mut_slice())!={n}: return false\n\tfor j in 0..<{n}:\n\t\tif buf[j]!={call}_bytes[j]: return false",literal(text.as_bytes()));
    }
    println!("\treturn true");
}
fn main() {
    // The nested command case is harvested from Mixer::push in vectors.rs.
    emit(batch_bytes(29));
    emit(batch_rate(29, 36));
    emit(batch_tick_rate(29));
    emit(batch_not_begun(29));
    emit(batch_older(29, 36));
    emit(batch_rate_changed(29, 36, 43));
    emit(batch_missing(29, 36));
    emit(offset_past(29, 36));
    emit(history_not_first());
    emit(listener_not_finite());
    emit(shot_stuck(29, 36));
    emit(voice_unbounded(29));
    emit(unknown_bus(29));
    emit(unknown_sound(29));
    emit(place_not_finite());
    emit(no_history());
    emit(render_rate(29, 36));
    emit(render_from(29, 36, 43));
    emit(render_size(29, 36, 43));
    emit(render_alloc(29));
    emit(shift_short());
    emit(sounds_bytes(29));
    emit(bus_twice(29));
    emit(sound_twice(29));
    emit(sound_refused(29, "test / λ"));
    emit(bus_same_id(29));
    emit(sound_same_id(29));
    emit(ratio("test / λ", -4.25));
    emit(cue_not_play("test / λ", 36));
    emit(listener_on_instance());
    emit(two_listeners(29, 36, 43, 50));
    emit(no_rate());
    emit(sound_heard_plain(29));
}
