# Excord gateway boundary — Draft, 2026-11-10 UTC

[observed] Product pin: **`0b5ce1a6909ea7453915f05d98b82fdc9c982a65`**.
Commands: `git clone --local ~/projects/exact2 ../_src/a0b/exact2`, read the
original's `remote get-url origin`, add that URL as `upstream` in the copy,
`git fetch upstream main`, `git checkout --detach FETCH_HEAD`. The original
checkout was only read for the clone and origin URL. All product paths and
line numbers below refer to this fetched pin, not the first S0's `c789d844`.
The upstream URL was `https://github.com/ccheever/exact47.git`.

## Bytes, framing and lifetime

| [observed] Stage | File and lines at the pin | Behavior |
|---|---|---|
| Request | `apps/excord/discord/client.ts:101`, `live.ts:384–441` | Gateway URL query is `encoding=json&v=9&compress=zlib-stream`; `fetch`'s `exactStream` mapper receives socket events. |
| Arrival | `live.ts:414–435` | Binary `event.data` goes to `gather`; already queued work preserves arrival order. Text frames bypass inflate and are JSON parsed or queued. |
| Packet | `discord/gateway.ts:133–161` | Save socket chunks, byte count and rolling tail. Only a socket message whose accumulated suffix is `00 00 ff ff` completes a packet. Join buffered chunks, then clear pending framing state. The marker may straddle socket messages. This is suffix recognition, not an arbitrary marker search. |
| Context | `gateway.ts:37–48,69,105–119,203–215` | `GatewayState.inflater` owns one `Unzlib`, pending bytes, UTF-8 carry and text chunks. A new connection creates it; disconnect/reconnect clears it, including a resumable reconnect. The Discord session can resume; the compression stream does not. |
| Decode | `gateway.ts:164–189` | `Unzlib.push(slice, false)` always keeps the stream open. Callback counts output and decodes complete UTF-8 prefixes; a character split across pushes is carried. Packet completion joins text, requires no incomplete character, then JSON parses. |
| Schedule | `live.ts:21–45,443–490` | Mapper: 64-byte compressed pushes until at least 64 KiB output. Digest: 1 KiB compressed pushes until at least 1 MiB output, then yields across turns. Packet progress stays in the queue. These thresholds can be exceeded by the last push. |

[observed] `live.ts:23–30` records historical product observations: about
40 ms/inflated MB for fflate on Hermes, 129 ms to inflate/parse/apply a 3 MB
READY on an M1 Max, and an 868 ms busy-M5 mapper incident. These are source
comments, not this lane's measurements. Our kernel timings exclude UTF-8,
JSON, store application, socket dispatch, queueing and scheduler yields.

## Limits and sizes

[observed] `live.ts:21,406` passes **16 MiB** as
`exactIndependentHttp.maxResponseBytes`. `js/src/prelude.js:618–634` admits
that hint up to 64 MiB and defaults streaming requests to 1 MiB when absent.
`vendor/ibex/crates/ibex2/src/host.rs:258–265` defines the transport ceiling
per WebSocket message; `transport/websocket.rs` and
`transport/darwin_websocket.rs:14–18` pass it to the respective transports.
It is a wire-message ceiling, despite the app's constant name `INFLATED_LIMIT`.

[observed] No compressed **gathered-packet total**, inflated packet total,
queue length or compression-ratio cap appears in `gather`, `inflate`,
`inflateSome` or `digest`. Several socket messages can form a single packet.
The browser's native fetch path does not implement this host admission hint.
The 64 KiB/1 MiB values are work scheduling thresholds, not refusal caps.
`apps/excord/windows/src/main.rs:9–14` and `android/src/lib.rs:17–22` raise
the Hermes heap to **256 MiB**, noting that a 16 MB READY exhausted 64 MiB.
Thus the repository supplies no finite application-level maximum decoded
gateway document size. A native decoder will need an explicit output cap.

| [observed] Frozen fixture cell | Messages | Compressed bytes/message | Inflated bytes/message |
|---|---:|---:|---:|
| HELLO / ACK | 12 | 15–50 | 9–42 |
| MESSAGE_CREATE | 72 | 21–626 | 497–2,095 |
| Base READY | 2 | 1,915–2,104 | 10,867–16,098 |
| Sized READY | 2 | 108,594–132,416 | 1,048,576 |
| Large READY | 2 | 322,249–406,107 | 3,145,728 |
| Explicit dictionary test | 12 | 193–235 | 39,055–50,655 |

[observed] These ranges come from `gateway-bench/recorded/corpus.jsonl` and
`timing-summary.json`. Fixtures are deterministic generated traffic, not a
production capture or an empirical message-size distribution. No live account,
phone, 16 MB READY or maximum-size connection was measured by this lane.

## Platforms and the native seam

[observed] The shared TypeScript executes in **lean Hermes** on native hosts:
Apple's app links `exact-js` (`apps/excord/apple/Cargo.toml:15–17`);
Windows embeds the bytecode (`windows/src/main.rs:1–14`); Android's reader
loads the bytecode/lean-VM library (`android/src/lib.rs:1–22`).
`js/Cargo.toml:7,16` names the lean VM. `app.json:15–43` names iPhone/iPad
(iOS 17+), macOS 14+, Windows and web; the Android app crate and
`diary/2026-10-28-local-auth-android.md` establish Android emulator work too.
Web uses browser JavaScript (`apps/excord/web/Cargo.toml`, `exact-js-web`),
not Hermes. This lane only ran macOS arm64 Hermes on Studio A's M5 Ultra;
it establishes no iPhone/iPad/Android/Windows device throughput.

[observed] Today's TypeScript/native seam is **JSON**, not an exposed pointer
or zero-copy typed-array FFI. `js/src/prelude.js:1181–1190` implements
`native.call` with `JSON.stringify(request) → host(6,"call",...) → JSON.parse`.
`js/src/native.rs:43–67` supplies synchronous `NativeModule::call` and
optional off-thread `later`; `prelude.js:1216–1229` sends a long call through
`exact-native:` with a 1 MiB response ceiling. On Apple, the separately linked
app module uses `dlopen` and a C function table (`host/apple/Sources/ExactKit/NativeModule.swift:1–40`).
Excord's `modules/apple/Host.swift:5–15`, `windows/src/main.rs:17–33` and
`android/src/lib.rs:25–40` currently answer only `op: "host"`.

[inferred] A native inflater could be linked into those modules and called
with a connection handle, but JSON arrays/base64 and copied return text could
erase part of the kernel win. A bounded binary host operation or moving the
inflate step into the socket/runtime seam would be the more direct integration;
neither exists as a gateway inflater API today. It needs host work on Apple,
Windows and Android, connection retirement/error handling, and a browser arm
or the existing fflate fallback. This lane changes none of them.

[observed] Bytes originate at the remote gateway, not an app-owned file
(`live.ts:405–435`). [inferred] Treat them as arbitrary untrusted input for
memory-safety/refusal purposes. Other Discord users control content fields,
though ordinary users do not directly choose Discord's compressed bitstream;
the server/fixture chooses compression and malformed transport bytes remain
part of the required decoder threat model.

## Other DEFLATE/zlib/gzip decode surfaces on this main

[observed] Inventory commands: tracked `git grep` for inflate/uncompress/
decompress/flate2/zlib/gzip/ZipArchive, PNG decoder/image loader searches,
and Cargo feature inspection. The 302-match search is retained privately at
`_src/a0b/build/decode-search.txt`; [source inventory](gateway-bench/recorded/product-audit.json)
records file hashes. Platform-owned PNG/HTTP codecs can hide their algorithm;
the table distinguishes an explicit DEFLATE decoder from a codec accepting PNG.

| [observed] Surface | Decoder entry / scope |
|---|---|
| Rust PNG display | `host/linux/src/image/png.rs:492–570`: png 0.18.1/fdeflate 0.3.7, row decode in the shared painted host; includes Windows and Android PNG paths. `host/linux/Cargo.toml:75` and Cargo.lock pin it. |
| Terminal PNG display | `host/terminal/src/image.rs:67–75`: `png::Decoder`/`next_frame`; same pinned png dependency. |
| Apple raster/canvas/snapshot/thumbnail | ImageIO at `host/apple/Sources/ExactKit/RasterImage.swift:423–428`, `AnimatedRaster.swift:173–177,227–228`, `AtomIcons.swift:120–123`, `Picker.swift:209–229`, `Mac/PictureInPictureWindowMac.swift:169–170`; `ExactSurfaces/Canvas2DImage.swift:166–167`; `ExactSnapshot/SnapshotLeaves.swift:386–409`; `host/ink/src/image/apple.rs:100–130`. PNG decoding is platform-owned. |
| Image editing/uploads | `data/src/image/apple.rs:295–298,442,501` and `apple_transform.rs:179,268,781` use ImageIO. Android's `host/android/canvas/src/main/java/dev/exact/canvas/ImageCodec.kt:60–69` uses ImageDecoder. Browser `host/web/storage-image.js:236–242,287` uses browser bitmap/canvas codecs. |
| App-owned photo editor | `apps/photo-editor/modules/apple/PhotoEditor.swift:281–290` uses ImageIO. |
| Game bake (tool, not shipped gateway) | `game/bake/src/lib.rs:467–470` uses `image::ImageReader::decode`, with PNG enabled in `game/bake/Cargo.toml:10`; `lib.rs:69`'s glTF import also decodes texture images. |
| Vendored optional Vello debug layer | `vendor/vello/src/scene.rs:747` calls png::Decoder for a debug texture; not the gateway. |
| Tooling/tests only | `scripts/png.mjs:25`, `host/web/tests/collection.mjs:236` inflate PNG IDAT; `host/render/tests/it/serve.rs:655`, `scripts/install-page.test.mjs:692`, `game/bench/feel.mjs:540–542` gunzip responses/recordings; fixture `world.test.ts:723–755` uses createInflate. Hermes installer/build support's `build_support.rs:2026,2264,2381` gunzips downloaded bundles. |

[observed] The tracked explicit application DEFLATE call sites found are the
gateway and Rust PNG paths above. Render/server gzip code is **encoding**
(`host/render/src/encode.rs:133–138`, `stream.rs:146–149`, `host/web/serve.mjs:1129`).
Windows' WIC entry `host/linux/src/image/windows.rs:36–39` handles the display
path marked JPEG/GIF/WebP (`jpeg.rs:1–11`, `png.rs:476–477`); PNG takes the
Rust path above, so WIC is not counted as another confirmed PNG inflate site.
[inferred] Browser/OS HTTP stacks may transparently decode gzip bodies, as
they may decode PNG internally; this source survey is not an audit of their
untracked implementation or a promise that all transitively linked code was enumerated.
