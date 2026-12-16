// Observe repeat inserts and close precedence directly through the pinned API.
use exact_scene::{Side, Tables, TextColour};
use exact_session::{after_close, api::Ended, resolved};
use serde_json::json;

fn main() {
    for order in [[0x11223344, 0xaabbccdd], [0xaabbccdd, 0x11223344]] {
        let mut scene = Tables::default();
        for light in order {
            TextColour::of_mut(&mut scene.sides).insert(
                7,
                (
                    TextColour {
                        node: 7,
                        light,
                        dark: 0,
                    },
                    String::new(),
                ),
            );
        }
        let answer = resolved(&scene, 7, "text_color").unwrap().unwrap();
        println!("{}", json!(["replace", order, answer]));
    }
    let left = Ended {
        unsaved: 2,
        unconfirmed: 1,
        within_ms: 2000,
        ..Default::default()
    };
    let message = after_close(Ok(37), Ok(left.clone())).unwrap_err();
    println!("{}", json!(["end", [true, true, left], 3, 0, message]));
    let error = after_close(Ok(38), Err("refused".into())).unwrap_err();
    assert_eq!(error, "refused");
    println!("{}", json!(["end", [true, false, left], 2, 0, ""]));
}
