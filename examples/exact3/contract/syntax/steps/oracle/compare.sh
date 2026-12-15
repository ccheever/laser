python3 "$dir/oracle/cases.py"
: > calls.bin
CS_STEPS_TRACE=1 ./compare cases.bin >expected.out
./compare inputs.bin >stock.out
CS_STEPS_TRACE=1 ./probe >probes.out
mkdir extra
(
    cd extra
    python3 "$dir/oracle/extra.py"
    : >calls.bin
    CS_STEPS_TRACE=1 ../compare cases.bin >expected.out
    cp ../launch.txt .
)
