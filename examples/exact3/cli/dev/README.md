# Development command

The dev group owns cli/src/ops/dev.rs and its submodules. These
are the planned interfaces. See ../coverage.csv for what has run.

| Rust interface | K entry | Ownership |
|---|---|---|
| run | xcli_dev, xcli_dev_step | One request retains its runner, active build and terminal loans until exit. |
| TerminalGuard::enter, is_raw, suspend, restore, drop | xcli_terminal, xcli_raw | One state per guard. Keep the saved mode through suspension. Consume it before explicit restore or drop. The panic hook has a separate immutable copy. |
| interactive_tty | xcli_terminal | Short-circuit the four host observations. |
| SourceTarget, InputWatch::new, watch_macos | xcli_watch | Each run has separate import sets for its web and macOS targets. |
| InputWatch::observe, rebuild | xcli_observe, xcli_rebuild | Keep partial observations until the next complete observation for that target. Compare snapshots around each callback. |
| RouteRow, match_route | xcli_route | Return a slot in a borrowed route table. |
| DevServer::bind, url, port, rebuilds | xcli_server | K requests listener operations and retains the chosen port and generation number. |
| BuildOutcome, DevServer::rebuild, shutdown | xcli_publish, xcli_shutdown | Publish the selected snapshot before releasing its predecessor. Shut down the listener before releasing run data. |

The host supplies filesystem and TTY observations and performs
requested child, listener and timer operations. Tests model the
terminal devices and the panic hook in private memory.
