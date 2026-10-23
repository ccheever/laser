# Withheld schedules (not shown to authors)

W1. Malformed then good: observe; yield; respond(200, "seq=x\nrow=a\n") (bad seq) → ignored, console empty, the watch fetches again (pending == 1 after yield); respond(200, "seq=1\nrow=a\n") → one print.
W2. Non-200 ignored: respond(500, "seq=1\nrow=a\n") → no print; next respond(200, "seq=1\nrow=a\n") → one print.
W3. Duplicate seq discarded: deliver (gen g, seq 5) twice → one print.
W4. Two queries interleaved: observe /a and /b with listeners printing "a"/"b"; yield; respond for the oldest request (/a) then /b → console ["a","b"]; unsubscribe both; drain.
W5. Unsubscribe during another listener's delivery: A's callback unsubscribes B's subscription (not just closes the registration) → B not called; listener_count == 1 after.
W6. Empty rows: respond(200, "seq=1\n") → one print with zero rows.
W7. Cancelled write: spawn write, cancel its task before yield → outcome Cancelled, pending list empty, net.requests() empty.
W8. Transfer to a closed resolver is refused: resolver closed before transfer → transfer fails and hands the obligation back; accept(reason) then discharges it.
W9. Decode: a line "row=" (empty key) → decode failure, ignored.
W10. Observe after close fails: close scope; observe → Closed; listener_count == 0.
