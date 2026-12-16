# Android publication study

## Frame transfer

The existing step oracle compared effect order and live state. It
missed the helper's owned bytes. Tag 11 observes the borrowed source
and Rust's actual copy before settlement. K requests the full size
before copying, including an empty success. A short destination stays
untouched. The original replay scratch held 8,192 bytes. It rejected
the unchanged Wasm control on a 13,364-byte frame. The replay now has
a separate 16,384-byte comparison buffer. Production accepts the
full slice length. The helper still receives its Vec from the caller.

The initial run of the sequence workload on this host used 104 bytes
each for the state and facts. The command was ./check.sh bench.
The shared compiler lowers the scalar read without heap storage.
Neither this microbenchmark nor the ratio of live input sizes
measures Android rendering, end-to-end allocation or process RSS.
The paired samples include the K call boundary and exclude setup.
