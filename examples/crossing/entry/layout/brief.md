# Flowline development trial

You own the complete operation for one page of text layout.
A page has two exclusive initialized disjoint arrays of u32
called widths and changes. The application retains widths.
Changes is scratch initialized with one adjustment per width.

For a page with more widths than changes, leave everything
untouched and return the given origin. Otherwise process each
width in order. Replace the width by its sum with its adjustment.
Advance the current coordinate by the new width and replace that
adjustment by the resulting coordinate. Start at the origin,
return the final coordinate and preserve any excess scratch.
Inputs are arbitrary 32-bit patterns. Arithmetic wraps modulo
2^32. Zero-length input returns the origin without any array
access. A following page uses that return as its origin. Each
page independently handles a short scratch array.

Use the Darwin Arm64 C ABI. The first view is in x0 and w1
(pointer and length), second in x2 and w3, origin in w4,
separate writable result slot in x5. Write the result in
that slot and return status zero in w0 in every case. Only
low word inputs are defined for scalar arguments. View lengths
range from zero to 2^32−1. Addresses and endpoints fit in
64 bits. Storage is ordinary, four-byte aligned, stable and
exclusive for each call. There are no observers of intermediate
states. No accesses outside the views and result slot. Preserve
the ABI. Do not depend on padding.

Aim for the fastest complete solution on an Apple M5 Ultra.
The entry will be aligned to 64 bytes and called out of line.
You choose all internal storage, control flow and scheduling.
No heap allocation, other runtime or callbacks. No external
tables or shared state. A private stack frame is allowed.
The same entry must handle every case. Optimize for shuffled
lengths 0 through 33 and for 257, 4,096 and 1,048,576 widths,
including chains of adjacent pages carrying the result. Expect
arbitrary and mostly-zero adjustments, unaligned vector starts
and invalid lengths. Consumption includes both updated arrays.

Return your implementation with a short account of the choices
you made, checks you ran, first obstacle, anything you could
not express and what you would try next. Work independently.
Do not seek out other submissions. No assistance, compiler
edits, tooling changes or changes to the contract. No cyber work.
This is unscored language development.
