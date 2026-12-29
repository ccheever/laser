# A JSON reader: what both programs have to do

Written on 2026-12-23 before either program. The same text goes to whoever writes it in Laser S and whoever writes it in Rust.

A library with a C interface. `Doc` and `Out` are 256 bytes that the caller owns, all zeros at first; what lies in them is up to you. Every function may be called with any
bytes as text, and must not crash, read what isn't there, or leak.

```c
typedef struct Doc Doc; typedef struct Out Out;             // 256 zero bytes each to begin with
#define NONE 0xffffffffu
uint32_t json_parse(Doc *d, const uint8_t *text, uint32_t n);          // 0 if fine, otherwise the number of a reason. What was in d before is gone either way
uint32_t json_root(const Doc *d);                                      // the number of the outermost value, or NONE
uint32_t json_kind(const Doc *d, uint32_t v);                          // 0 null, 1 false, 2 true, 3 number, 4 string, 5 array, 6 object. NONE if there is no value v
uint32_t json_len(const Doc *d, uint32_t v);                           // how many items or members, or bytes of a string. 0 for everything else
uint32_t json_item(const Doc *d, uint32_t v, uint32_t i);              // item i of an array, or value of member i of an object. NONE if there is none
uint32_t json_find(const Doc *d, uint32_t v, const uint8_t *name, uint32_t n);     // the value of that member, or NONE
uint32_t json_set(Doc *d, uint32_t v, const uint8_t *name, uint32_t n, const uint8_t *text, uint32_t m);    // member gets this value, given as JSON. 0 if fine
uint32_t json_remove(Doc *d, uint32_t v, const uint8_t *name, uint32_t n);         // 0 if it was there
uint32_t json_write(const Doc *d, uint32_t v, Out *out);               // the value as JSON goes into out, instead of what was there. Gives its length
uint32_t json_copy(const Out *out, uint8_t *to, uint32_t room);        // the bytes of out, as many as there is room for. Gives how many
void json_end(Doc *d); void json_end_out(Out *out);                    // gives all memory back and leaves zeros
```

**Reading.** JSON as RFC 8259 says, in UTF-8. Refused: bytes that are not UTF-8, a byte order mark, control characters in strings, a `\u` escape that is half of a surrogate pair,
anything behind the value, and more than 512 arrays and objects in each other. Numbers can have any length.

**Values have numbers.** The number of a value stays good until `json_parse`, and until the value or something around it is replaced or removed. What a number leads to after that is up to
you, as long as nothing crashes.

**Objects.** Members stay in their order. If a name comes twice, the last value counts and stands where the first one stood. Looking up a name in an object with 10,000 members has to be about
as quick as in one with 10. `json_set` replaces a value where it stands, or adds a member at the end. If the text isn't JSON, nothing changes. `json_remove` keeps the order of the others.
Replacing and removing may leave unused memory in the document until the next `json_parse`.

**Writing.** Without spaces. Numbers are written byte for byte as they were read. In strings only `"`, `\` and what is below 32 is escaped: `\b \t \n \f \r`, others as `\u001f` with small letters.

**Limits.** Texts of up to 256 MB. Time: a document of 1 MB takes less than 100 ms to read.
