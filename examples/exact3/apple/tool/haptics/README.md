# Apple haptics

The build lends UTF-8 text and initialized output windows. Only a successful
return publishes a prefix. Negative lengths request more capacity. Internal
arenas die with the call. Resource bytes stay original through staging.

| Rust item | K interface | State and ownership |
| --- | --- | --- |
| ahap::Validation, audio, waveforms | at_ahap_validate result | K collects the audio flag and ordered decoded waveform paths or the first refusal. The caller takes the resulting frame. |
| ahap::validate | at_ahap_validate | K owns JSON normalization, dictionary decoding, timing and parameter checks. |
| haptics::Patterns, Default | at_haptics_select | K builds a sorted cue and file selection in job storage. Empty bindings produce the empty selection. |
| Patterns::for_plan, read | at_haptics_select, at_haptics_admit | K validates bindings and asks the build for resource reads and plan facts. The build owns plan, manifest and filesystem handles. |
| Patterns::stage | at_haptics_stage | K orders directory removal and confined writes. The host executes the selected operation. |
| action_prefix | at_haptics_prefix | K selects worker, origin, captured or session prefix from borrowed options. |
| link_press | at_haptics_press | K selects PressFeedback and writes the Swift hook. |
| Patterns::link | at_haptics_link | K writes header, Swift and ordered source names. The build adopts each result. |

Run ./check.sh with the lane environment and RUST_TREE set to the Exact3
reference. The planned benchmark is paired optimized validation on the same
mixed audio and transient bytes with full output consumption and process
peak memory. No timing gate applies.
