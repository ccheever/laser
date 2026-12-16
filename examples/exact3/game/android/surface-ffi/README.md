# game/android/surface-ffi in Laser K

Interface plan. See coverage.csv for what runs today. Outstanding operations and their storage remain with Rust. Run ./check.sh with RUST_TREE pointing at Exact3 and the port tool environment loaded.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| RawJavaVm, android_window, jni_on_load | host references and register request | JNI owns VM, Vulkan consumes window reference |
| api_level | as_sdk | host lends NUL terminated property |
| AAudioOutputStream, open_aaudio_stream, MobileAudioStream.sample_rate_hz, request_start, request_pause, request_stop, is_disconnected, Drop | as_step, as_pull, as_wake | control thread owns stream until close joins callbacks, host executes NDK and atomic operations |
