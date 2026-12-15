## For the lead

No shared changes needed. The tree child cursor uses a u32 slice with
two header words and three per frame. Use a five-word inline array for
measured walks. Keep a nine-word u64 text checkpoint only for raw walks.
A request returns 0 for done, 5 for own text or 6 for child lookup, and
writes the key and child ordinal. Step returns 1 for progress, 2 for
a child, 3 for anonymous text and 4 for a retry with more capacity.
