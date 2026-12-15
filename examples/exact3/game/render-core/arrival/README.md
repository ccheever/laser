# Shelf arrival

./check.sh builds the combined adapter. The original tests include
two ignored exhaustive laws, selected separately by the adapter.
The differential extracts the waiting decisions and pinned KeySet,
uses a recording callback and compares both retained order and
the sorted owner drain. A waiting shelf is identified by Rc equality
in the host. K never dereferences that value or treats an address as
an integer. Each drain has a separate ordered index. Callback-added
waits stay outside the active drain and can be merged afterwards.
The host also reuses the producer size and identity checks.
