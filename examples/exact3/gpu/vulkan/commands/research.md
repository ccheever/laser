# Commands evidence limits

K consumes typed device command tags. It determines Work, native-present tail, remaining recording work and borrowed-target acceptance in one pass. It also emits the two zero-block words and converts viewports to Vulkan coordinates. No serialized command bytes are decoded here.

Executing the rest requires the live preflight view, resource and barrier tables, a native command pool and a driver to submit and read pixels. The borrowed presentation target includes an ignored driver test. The Rust library gate removes these cases on this host.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

Ordered pairs exercise empty writes, transient textures, shared and native
targets and recorded work on both sides of a present. The longer traces
distinguish the first native tail from later native presents. The viewport
cases compare signed zeros and finite overflow by bit pattern.
