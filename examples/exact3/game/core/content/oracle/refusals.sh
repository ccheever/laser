# Copy the stock constructors verbatim, omitting the target panic bridge.
{
    cat "$GROUP/oracle/refusals.rs"
    sed -n '/^macro_rules! refusals {/,/^}/p; /^refusals! {/,/^}/p; /^fn content_limit()/,/^}/p' "$RUST_TREE/game/core/src/content.rs"
} > "$TMPDIR/refusals.rs"
