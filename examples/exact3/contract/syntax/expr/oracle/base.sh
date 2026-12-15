# The lead owns the shared tree. Verify the input, then refresh only the
# disposable join so an older integration checkout also runs current base.
base="$src/../../base"
cp -R "$src" "$here/syntax"
src="$here/syntax"
python3 -B "$base/refresh.py" --write "$src/vendor/base"
python3 -B "$base/refresh.py" "$src/vendor/base" | tee base.log
