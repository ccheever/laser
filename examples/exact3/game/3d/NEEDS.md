# Requests to other crate owners

No open request. The three entries in [SEAMS.tsv](SEAMS.tsv) concern
3D's own model and animation accounting and active slot index.
They affect eight distinct source files with 4,266 Rust lines.

Core owns entity and instance identities. Render-core owns payload
and pipeline handles and the callbacks that consume draw commands.
The device owns frame transport. The adapter borrows these values
at the existing provider boundaries. No new definition of those
types is needed to move these three operations into 3D's K code.
The [vendor manifest](vendor/sources.sha256) pins the provider copies.
