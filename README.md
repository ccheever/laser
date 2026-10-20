# Fire

An agent-native systems language. Status: design phase, nothing to run yet.

Fire is designed for a world where most code is written by agents and reviewed by humans. Its goals:

- **Verifiable:** effects and capabilities in function signatures, contracts (`requires`/`ensures`) with checking from runtime asserts up to proofs, deterministic by default, and a compiler you can query.
- **Fast:** no GC and no runtime, Tiger-style static allocation and bounds checked by the compiler, and Wasm output with close to zero overhead.
- **Fast to compile:** explicit signatures at module boundaries, per-function incremental builds, and a content-addressed build cache shared across machines and agents.
- **Interoperable:** first-class C ABI and header import, plus TypeScript as the light scripting tier (`import { f } from "./x.fire"`).

## Toolchain

| Name | Role |
|---|---|
| `fire` | compiler / CLI |
| **kiln** | build system + shared content-addressed cache |
| **pilot** | instant IR interpreter / REPL (no build step) |
| **forge** | index, docs, and audit site on top of npm |

Packages are distributed through **npm**.

## Docs

- [Design doc](docs/design.md)

## License

MIT. See [LICENSE](LICENSE).
