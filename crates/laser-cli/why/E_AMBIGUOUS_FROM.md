Two derived conversions would accept the same payload type.

`#[derive(From)]` generates one conversion per distinct single-payload variant. Use distinct payload types or write the variant constructor explicitly.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#3-data-shaping-two-generated-declaration-forms-and-one-derive).

Failing program:

```laser
#[derive(From)]
enum Error { Input(string), Output(string) }
```

Fixed program:

```laser
enum Error { Input(string), Output(string) }
fn input(message: string) -> Error { Error.Input(message) }
```

Related: `E_INVALID_TRY`, `E_IMPLICIT_CONVERSION`.
