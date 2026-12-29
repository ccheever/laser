# One program with JavaScript

`shop.lsrr` is the program, `rows.ts` says what a row is for both sides, and `main.mjs` uses it with one import.

    python3 ../../laser.py build shop.lsrr --wasm out && node main.mjs      # or bun, or `bun build main.mjs` for a browser
    python3 ../../laser.py build shop.lsrr --js -o out/shop.dylib           # for Ibex, and `main.mjs` stays as it is
    (cd ../../../one/js/bridge && cargo run --release --example run -- "$OLDPWD/main.mjs" "$OLDPWD/out/shop.dylib")

`out/shop.d.mts` has the types. All print what is in `said.txt`. `../../README.md` says what goes through, and LLP 0068.012 why.
