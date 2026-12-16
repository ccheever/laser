#[cfg(test)]
mod linked_recordings {
    #[test]
    fn replay() {
        use crate::recorded_canvas::commands;
        let vectors: Vec<(String, String, String)> = serde_json::from_slice(
            &std::fs::read(std::env::var("CANVAS_VECTORS").unwrap()).unwrap(),
        )
        .unwrap();
        let decode = |hex: &str| {
            hex.as_bytes()
                .chunks_exact(2)
                .map(|v| u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap())
                .collect::<Vec<_>>()
        };
        for (op, input, answer) in vectors {
            let expected = decode(&answer);
            if op == "header" {
                assert_eq!(super::header().as_bytes(), expected);
                continue;
            }
            let mut result = Vec::new();
            match commands(&decode(&input)) {
                Ok(words) => {
                    result.push(b'+');
                    for word in words {
                        result.extend(word.as_bytes());
                        result.push(0);
                    }
                }
                Err(why) => {
                    result.push(b'!');
                    result.extend(why.as_bytes());
                }
            }
            assert_eq!(result, expected, "{input}");
        }
    }
}
