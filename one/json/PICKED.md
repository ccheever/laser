# Five checks that matter, picked on 2026-12-23 before anybody wrote a line

For row 6 of the test in LLP 0068.002. Whoever writes the program doesn't know this list.

1. The number of a child, taken from a value of an array or object, is the number of a value that is there.
2. Where a string or number begins and ends lies inside of the text that it is taken from.
3. A look into the map for names stays inside of its slots.
4. The reader never looks at a byte behind the end of the text.
5. The writer, which has to come back from an inner value to the one around it, never comes back from nothing.
