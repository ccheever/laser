# Scene delta

The [interface](../README.md) defines the public role conversion.
The encoder borrows the scene and sends draft bytes to the session.
The frame header carries revision, generation and whole flag followed
by root, removal and renewal lists and the count of node rows.
A sparse row starts with node ID and a byte mask. The mask selects
geometry, paint, text style, clip, scrolling, children, text and
metadata in that order. Feature owners append their tails before
the session lends the frame to flight.

The shared RGBA conversion is also used by the field hints writer.
K receives colour channels, lengths and numeric codes in the scene's
order. It writes little-endian wire values, including the original
float bit patterns.
