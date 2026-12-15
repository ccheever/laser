# Port study

[observed] The first 7 share vectors grew to 40 tests covering the two source cases, host calls, seeded schemes and token traces. See evidence.json. A real directory was required for three registry declaration tests. A symlink yielded 7 passes and 3 failures with “must be the registry's real declarations directory”. Copying declarations fixed the setup. The registry lists all three link units as dev dependencies.

[observed] The 100,000-call baseline (oracle/baseline.json) includes identical Rust payload construction on both sides. Median time 5.49 ms Rust and 11.44 ms K, median whole-process peak RSS 2,146,304 bytes each. K revalidates UTF-8. This is a shared-host smoke measurement. It neither isolates allocator costs nor establishes replacement parity.

[inferred] Keep the dense token set for this experiment. Removal is linear. The adapter grows a loan on request and owns its physical lifetime. Rust still supplies generic Serde trait projection and callback invocation. The empty URL scheme and the distinction between a missing and an empty PNG both affect behavior. The exact output checks catch these distinctions where bounds evidence alone cannot.

[observed] The final 52 cases add backend decoding, reordered or omitted fields, null versus empty fields, surrogate pairs, duplicate and invalid fields, byte arrays and a short-loan retry. K handles the JSON format using local helpers adapted from the documents port and base snapshot 001. Rust provides trait projection at the adapter. Other Serde formats are outside the K wire comparison. Repeating the 100,000-call baseline after adding the codec measured 5.142 ms Rust and 12.250 ms K with whole-process median peak RSS 2,179,072 and 2,146,304 bytes. The final samples replace the initial smoke run in oracle/baseline.json.

[observed] The final build also validates the JSON syntax of unknown fields before decoding the public payload. The reused scanner and quoting helpers are local prefixed copies. The published base snapshot only includes text and vector. The integer record import update does not change these standalone test and Wasm builds.
