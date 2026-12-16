# Compiler feedback from the Exact3 port

[Compiler requests](COMPILER-REQUESTS.md) gives the measured status of each
case on compiler `3214567e`, commands to run it and the limits that still
cost the port work. Use that status for the inputs in [repro/](repro/).
Comments on the original inputs describe the failure each file tests.
[Workarounds](workarounds.md) collects K alternatives by item number.

Keep `repro/08-keyword-field-hang.lsrk.txt` outside automatic builds.
Copy it to a scratch `.lsrk` and run with a time and memory bound.
