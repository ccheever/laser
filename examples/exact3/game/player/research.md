# Playback and realtime handoff

## Results

All 109 vectors passed optimized native, forced sanitizer, Pilot and freestanding Wasm. Twelve mutations failed. Lean approved 175 of 275 sites per target, leaving 100 runtime checks. The reference and overlay passed 32 tests each with music enabled. All 32 threads entered K. Web Sounding passed 17 tests and five of those threads entered K, including warmed allocation, refusal and digest cases.

## Boundaries

K requests ticks, shifts and resynchronization, sets skip credit and fades, updates lead histograms, mixes planar PCM and applies gain. The digest uses the unchanged data implementation. Music tick sizing and mixing use the unchanged music implementation. The build joins the records because gain, digest and mixer state contain floats or nested values. The integer-only import change cannot carry those records across calls. The audio, host, music, core and data snapshots were copied through integration revision 4c2a6677. Audio has wire and ledger helpers, but no complete compatible Mixer and Rendered service. Rust still decodes banks and commands, invokes the mixer, iterates sound events and holds the ledger, receipt, FIFO and refusal text. The fast clock negative control is implemented but the default tests do not set that compile-time flag.

PlyRing replaces the handoff deque with packed packet offsets and a separate fixed-slot realtime ring. K handles metadata, byte copies, rejection and drop accounting, generation checks, command budgets and drain order. Host locks protect queue publication. The fixed 32 by 65,536-byte realtime payload costs about 1.875 MiB more initial capacity than the original 4,096-byte slots. K selects callback steps and writes channel data and tail silence. Rust executes the locks and atomics and owns the mixer swap. MusicBridge requests the next tick through PlyBridge. The scheduler, queue factory and backing buffers remain external. A native-only base vector with call-local arena lifetime does not supply a persistent locked buffer shared with the callback.

## Limits of the samples

The differential set checks stretch, clock progress above 2^53, lead boundaries, first-quantum skip and resync counts, whole-tick shrink refusal, silence, admission, volume, route changes and callback lengths. It uses empty-bank mixer completions. A shrink by an entire tick really is refused at 1 kHz, and the replay checks the counter on that branch. The native music, allocation and scripted stream cases cover more input than the standalone differential replay. No all-K audio pipeline or end-to-end performance result follows from these samples.

The eleven pairs in oracle/bench.txt time 100,000 stretch calls per arm. The Rust median was 50,459 ns and K took 77,792 ns including the ABI. Maximum resident size was 1,949,696 bytes for the shared process. This scalar workload excludes queue allocation and real playback.
