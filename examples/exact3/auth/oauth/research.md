# OAuth port study

## Identity

The first slice compares 35 Rust answers including the test collision pair,
UTF-8, NUL, empty strings, SHA padding transitions and lengths crossing a byte.
Two private tests cover malformed UTF-8 and short output. A mutation removing
the length prefixes fails all 35 oracle checks. Lean leaves runtime checks
(see evidence.json). The framing loop streams into 64-byte blocks with u64
positions and no heap or pre-concatenation. Base 005 supplies SHA compression,
hex and UTF-8 unchanged. The borrowed array follows the explicit write and
publication convention in LLP 0037. No change to the compiler is proposed.

## Diagnostics and transport

The error visitor reads every unknown value as JSON, while the token
visitor skips unknown fields as serde IgnoredAny. Both preserve duplicate
names until the schema can judge them. The K visitor accepts positional
token records and validates the bearer and identity before publication.
The initial replay compared acceptance, lifetime, refusal, retryability,
display text and code. It did not compare all decoded fields or I/O.
Base 005 supplies the cursor, string decoding and decimal conversion.
The check joins unchanged vendor files, normalizing indentation and
removing sibling imports. The name check uses secrets/lib and its grants
text dependency verbatim.

The first account_key benchmark in oracle/baseline.csv includes both
implementations in the same optimized process. K was slower on all
eight pairs. Peak RSS covers both, without a separate heap comparison.
There is no independent noise control or adoption claim.

## Endpoints and field checks

129 additional comparisons cover the URL lists in tests/session.rs, name
boundaries, controls, encoded duplicate and reserved query fields, port
ranges and callback schemes. The IPv6 reader comes from grants/local.
The local URL subset has no complete IDNA or WHATWG host normalization.
Acceptance outside these cases remains a risk, especially malformed domains.

## Durable records

The reader respects unknown-field rejection and distinguishes null,
absent, legacy integer and precise deadlines. Using the Rust lease API,
21 vectors compare committed revision or refusal. Accepted canonical
inputs must serialize byte-for-byte, including omitted zero turn and
the original deadline type. The 264 checks include short and malformed
input, but do not exhaust serde untagged representations.
