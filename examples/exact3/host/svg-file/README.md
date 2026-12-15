# exact-svg-file

## Interface and ownership

| Rust item | K counterpart | Owner |
|---|---|---|
| Error { line, message }, Display, Error trait | SVG error status, line and UTF-8 diagnostic | K selects the first failure and its context. Rust materializes the public error. |
| MAX_DEPTH, MAX_ELEMENTS | SVG_DEPTH, SVG_ELEMENTS | K enforces the document bounds. |
| DEFAULT_SIZE | svg_size defaults | K owns both dimensions. |
| Natural { width, height, view_box }, Default, read, size | svg_read and svg_size, optional f32 payloads | K reads the first matching attribute and resolves dimensions. Caller owns the returned metadata. |
| sniff | svg_sniff | K borrows bytes and decides the UTF-8 prefix. |
| natural | svg_natural | K stops at the root tag. Caller discards scratch on failure. |
| xml::Event (Start {name, attrs, empty, line}, End {name, line}, Text), xml::Tokens {events, has_doctype, has_cdata} | svg_xml event stream and flags | K allocates ordered spans and maintains the open stack. The caller owns backing buffers. |
| xml::tokenize, xml::root_tag, xml::decode | svg_xml modes for full, prefix and references | K validates, charges raw style text, decodes entities and publishes only a completed result. |
| parse, lower::lower (reexported limits only) | svg_parse | K tokenizes, cascades and traverses the document, selecting operations and warnings. |
| SvgOp (CreateView, SetProp, SetStyle, SetChildren, AttachRoot) | operation tag, id and typed payload | K orders operations. The adapter materializes kernel types. |
| Document {ops, root, svg, natural, warnings, text, fonts} | svg_parse result | K assigns node and font ids, owns the ordered children and warning budget. Caller releases published results. |
| Document::islands | svg_islands | K checks mask, filter and style membership across the borrowed ops. |

These are interface targets. See coverage.csv for the current subset.
