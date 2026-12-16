# Dependency probes

Run `python3 -B repro/providers.py` here with the compiler and scratch
environment set. [providers.json](providers.json) records the observed
signatures, diagnostic text, source inventory and compiler pin.

The probe runs the syntax owner's production join. If the join fails,
it records that error and inventories matching declarations directly.
It never imports a previous build from the scratch directory. The CLI
probes use the driver's own staging code, sibling modules and import
order, with the available forma_params declarations.

| Probe | Result at this revision | Remaining work |
|---|---|---|
| graph.lsrk | cli_source_graph missing | Load app sources, packages and roots |
| params.lsrk | cli_params_of missing | Load the complete app parameter index and design payloads |
| session.lsrk | cli_compile_path_all imports and returns a CliCompileCall | Supply the producers that complete the request with a checked plan or diagnostics |
| parse.lsrk | Syntax join fails on cs_norm_row7, no cs_parse declaration found | Return component, style, attribute and expression spans or the original parse error |
| format.lsrk | Same failed join, cs_format() returns a request code | Complete the parser and formatter requests with the canonical source or error |

The combined adapter uses the separate Forma design grammar. Success
there does not establish a complete Contract source parser.
