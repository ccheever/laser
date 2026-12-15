# Android gesture and layout motion

See the [public interface](../README.md) for all operations. Each
Android session owns its platform feel, gesture registration IDs,
active height handles, commit and haptic queues. The motion provider
holds the arena, animations and reorder runtime. The host supplies
pointer data and measured rectangles. The adapter lends the next
operation its typed values, then reports acceptance and consumes
publication requests. Detach retires the node in both stores.
