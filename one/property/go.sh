F="-O3 -w -fno-strict-aliasing -include stddef.h -I$HOME/projects/laser-s-loops/r"
sed -e 's/printf("%llu\\n", work(W0, /World *volatile hidden = W0; printf("%llu\\n", work(hidden, /' reg.c > hid.c; cp hid.c lab/hid.c; grep -c hidden hid.c
clang $F hid.c get_s.c -o h_c.out & clang $F -flto=thin hid.c get_plain.c -o h_c_lto.out & clang $F -flto=thin -DUSE_S lab/hid.c get_s.c -o h_s_label.out & clang $F -flto=thin -DUSE_S hid.c get_nomask.c -o h_s_nomask.out &
wait
for x in h_c h_c_lto h_s_label h_s_nomask; do [ -f $x.out ] || { echo "$x: not built"; continue; }; for k in 1 2 3; do /usr/bin/time -l ./$x.out > $x.t 2>&1; awk 'NR==1{o=$0} /instructions retired/{i=$1} /cycles elapsed/{c=$1} END{printf "%s %.2f %.2f\n", o, (i/5e7-3.25)/2, c/5e7}' $x.t; done | sort -k3n | sed -n 2p | awk -v x=$x '{printf "%-11s out %s instructions a read %s, cycles a turn %s\n", x, $1, $2, $3}'; done
otool -tv -p _work h_s_label.out | awk '/_main:/{exit} NR>3{print}' | cut -f2- | sed -n 20,46p
