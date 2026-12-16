# Unavailable producer interfaces

Each file is a small consumer of the missing operation or record in
the accompanying handoff. Stage each beside an unmodified copy of
`../../shared/shared.lsrk` named `shared.lsrk` and run
`laser check <name>.lsrk`. The checks are expected to reject unresolved
imports until the producer is available. These probes describe missing
interfaces. They do not identify language errors. The implementation
and the green tests do not depend on these files.
