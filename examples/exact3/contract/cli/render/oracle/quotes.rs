// The right edge advances until first = 206. At 207 the window ends exactly at the trimmed length.
for col in [160, 161, 201, 206, 207, 208] {
    quoted(&"a".repeat(300), 1, col, col + 1);
}
