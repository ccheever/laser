# Development style traces in K

The interface below defines the port boundary. See coverage.csv for evidence by file.
K operates on borrowed UTF-8, plan and snapshot views. The caller retains those
inputs through the last request and releases the storage for the installed table
and returned trace. A failed read publishes no table. A failed trace publishes
no prefix. Names below have the es_ prefix.

| Rust public item | K operation and state owner |
| --- | --- |
| style_property | property searches the immutable schema and owns the byte-distance rows and ordered suggestions |
| StyleRead for CoreEngine, style_trace, style_trace_from | trace_start orders mapped compilation, snapshot and table reads. The engine owns the committed frame and plan. |
| read_trace | trace selects source, owner, winning range, token links and next ancestor. K owns ordered publication and refusal. |
| SelectionTable, Deref to contract::DevelopmentTable | install checks the envelope. The location catalogue stays with contract. K owns selection bytes, indexes and lookup. |
| SelectionTable::read | install, decode check digest, split locations and install typed omissions |
| selection, token_selection | lookup and token select a record or a side by key, tuple and darkness |
| selection_program | program extracts bytes for the plan decoder |
| selection_reads | reads owns pending derives, seen set and sorted unique path order |
| omitted, omitted_counted | omitted probes the installed index and charges visits, including deferred failure |
| selection::resolve (internal) | resolve requests evaluations in the committed frame and checks winners, guards and inputs |
