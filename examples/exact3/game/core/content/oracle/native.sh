# The owner ABI has its own private archive and independent skip controls.
(
    mkdir -p "$TMPDIR/native-owner"
    cd "$TMPDIR/native-owner"
    cp ../vectors .
    python3 "$GROUP/oracle/owner.py" > providers
    . "$GROUP/oracle/owner.sh"
    python3 "$GROUP/oracle/owner_controls.py"
    python3 "$GROUP/oracle/owner_replay.py"
)
