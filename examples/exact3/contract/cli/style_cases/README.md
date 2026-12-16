# Style, theme, border and warning inputs

Run `./check.sh` here after sourcing the lane environment.
The [observer](../corpus_cases/README.md) runs one original body
per process. The theme assertion with an expected panic checks
the actual payload. Its different panic remains among the 20 stock
failures. Ten separate probes cover 54 subsequent calls.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/borders.rs | 17 | 57 | 4 |
| it/color_scheme.rs | 4 | 15 | 1 |
| it/color_spaces.rs | 2 | 6 | 0 |
| it/disabled_look.rs | 1 | 1 | 0 |
| it/shadow_and_case.rs | 3 | 17 | 0 |
| it/style_hosts.rs | 4 | 5 | 0 |
| it/styles.rs | 39 | 563 | 1 |
| it/styles_rows.rs | 26 | 279 | 5 |
| it/theme.rs | 13 | 84 | 9 |
| Total | 109 | 1027 | 20 |

K scans all 1,081 source calls and checks the observed compilation,
formatting and warning results. It decodes returned plan images and
checks repeated formatting where the output was passed back as input.
The vocabulary group handles three command inputs. Its stdout and the
lowerer's warning information decision are checked on both targets.
The checker also requires mutations in lexing and plan encoding to
fail. Rust still runs the compiler, formatter, sessions and rendering.
