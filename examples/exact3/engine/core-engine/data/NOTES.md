## For the lead

Use the state prerequisite selection for the EA verdicts and clock
constants. No shared layout change requested. CeEngine.module_samples
names an exclusive word store, empty on open and reset on close.

The group installer is oracle/adapter/install.py, function install(package)
where package is the scratch engine/core-engine. It expects ce_bindings.
Run it after the state and engine installers. It edits module_samples and
conditional initializers in the scratch lib.rs, surface_messages and
conditional storage types in state.rs, and the three assigned sources.
Witness instrumentation is for the isolated group check only.
