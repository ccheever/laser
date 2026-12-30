# Notes

`./build.sh` makes `market.dylib` from `market.lsr`. `market_laws.lsr` says what has to hold for it, among others against a plain, slow market:

    LASER_CACHE=$PWD/tmp/laser-cache python3 -B r/laser.py ask market_laws.lsr --seconds 10

## Decided where SPEC.md leaves it open

- An id is a number: after `buy 007 ann 5 1` the answer is `ok 7`.
- An id "first came" with the order that was accepted with it. A refused command changes nothing, so it doesn't count for the order in `leave`.
- `change` answers `changed ID` and then its trades. It has no `ok` line.
- If the answer has more than 4294967295 bytes, `run` stops early and gives 4294967295, because no larger number fits.
- Bytes of `out` behind the answer may change too, up to `out_len`.
- `out_len` can be at most 2147483647, which is less than SPEC.md allows. For more, the program stops with a message: no function of S takes a longer list from C.
- The lengths in the C function are `size_t`, as S makes them, and `uint32_t` in SPEC.md. A call with `uint32_t` works if the upper half of the register is zero. That is so for each length that was loaded or computed as 32 bits, but no ABI promises it.
- All commands are read before the first one is done. That takes 24 bytes of memory for each command, and about 50 more for each new order. Without memory the program stops, as S does it.
- `leave` also passes the orders of this owner that don't rest any more, but each one only once in the whole run.

## What cost more than one attempt

- Arms of a `match` are bare names, `Buy, Sell:`, while the same case is `Verb.Buy` everywhere else. I wrote `Verb.Buy:`, and `expected :, found '.'` says where, but not what is wrong.
- A piece `out[a..+160]` doesn't go where a `u8[160]` is wanted, although its length is known. It needs `as u8[160]`. The message (`to is u8[160], not u8[]`) could say so.
- `u32 *% u32` in a sum of `u64` stays 32 bits. Here the message told me what to write.
- `for piece, _ in text by 64:` is refused with `there is no _ here`, while `for _ in 0..<n:` is fine. One leaves the number out.
- Two files that I `use` both have an `add_number`. The message says what to do (`use text as t`), and `x.t_add_number(n)` works then.
- My own mistake: words padded with zeros and compared as one `u64`, so `buy\0` was `buy`. Plain `word == "buy"` is right, shorter and faster.
- Which function becomes part of its caller decides a few percent, and nothing tells beforehand: `say` needs `inline`, and a call for the rare long numbers in `add_number` made all short ones slower. `show --ran` counts instructions by function, and that found both.
- My first index looked at 16 slots at once with vectors. The library's `Map` for names and a plain table of slots for ids are as fast and 47 lines shorter. I should have measured those first.

## Looked for and not found

- That `where --ran 'COMMAND {}'` tells where the time goes in a library, by lines of S. Only `--help` says so, and the README says that `where` runs a `main`. So I wrote a profiler for the C first.
- A length of 32 bits in a C function. `u8[0x100000000]` beside a `u32` gives the right declaration, but then all 4 GB are checked for overlap. Instructions of its own (`raw f arm64:`) are refused for a `pub fn`.
- Words of 128 bits, or an addition that gives its carry. `Cash` and `add_cash` do it by hand.
- A way to keep the lent `out` in a record. So `edit out` goes through every function that answers something.
- How a number becomes a case of a sum. A constant table of cases does it.
- How large a record with a sum in it is. `size(R)` is refused with `R has no size that a file could rely on`, so I looked into the generated C.
- How large a list from `room` may be before it costs something. Asking for more than needed turned out to be free, and asking for nothing cost about 4 %.

## What helped

- `doubt` showed two lines that the program didn't need, and four gaps in my laws. Of 512 planted mistakes the laws miss 51 now. I went through these: nearly all change only the time or the memory, or nothing at all. The others show only in an answer over 4 GB or with over 16.7 million price levels, and those I tested outside of the laws.
- `stops` said that `run` might lead to more than 1000 calls in one another. That was a recursion for long numbers, and it is a loop now.
- `soon`: asking for what the next commands need saved about 15 % in all, and a quarter of that came from asking a second time, for what the first answer points to.
