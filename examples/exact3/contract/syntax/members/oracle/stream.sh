python3 "$src/oracle/driver.py" release stream stream --extern "members_ffi=$here/libmembers.rlib" -L "$here"
./stream | tee stream.log
