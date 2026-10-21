# Portable data module

[observed] Run `cargo build --workspace`, then
`./target/debug/laser test examples/data_module` (seven deterministic tests)
or `./target/debug/laser run examples/data_module` (a local ArticleCard printed
as compact JSON). Structured run records are available with `--records <path>`.

[observed] `Article` is an explicit value record with an internal body;
`ArticleCard = Article.{ slug, title, favorited, favorites_count }` is the
public wire shape. `ArticleEdit = Article.patch { title, body }` decodes
editable input and applies it without making slug editable. The added test
checks omitted body preservation and exact public JSON that excludes body.
The six original tests retain their behavioral assertions and wire fixtures,
using ArticleCard as the decoded public type.

[observed] `DataError` derives From, so `?` carries NetError and JsonError.
Every variant has one distinct payload: the former inline Http/UnknownSource
fields and unit Arguments variant now use HttpStatus/UnknownSource/
BadArguments records. The public variant shape changed accordingly.

[observed] `answer` fetches through a client narrowed to
`https://api.realworld.show` and requires lexical `provide … as net`.
`Store.api_path` selects the path prefix; tests use `/api`. The fake returns
a direct ArticleCard for `article` and an array for `articles`; `parse` is
its explicit ingress. This slice does not adapt live RealWorld response
envelopes or implement secret storage. `answer` takes an owned argument list
because v0 rejects a borrowed list across await. The runnable main uses local
data; tests cover the network seam with Caps.fake and scripted responses.

[observed] Generated records, apply, and conversions are inspectable with
`laser query expand examples/data_module/data.lsr:ArticleCard`, `:ArticleEdit`,
and `:DataError`.
