set -eu
d="$TMPDIR/nt"
abi="$d/abi"
printf '%s\n' 'LIBRARY ntdll.dll' EXPORTS NtCreateFile RtlNtStatusToDosError > "$d/ntdll.def"
printf '%s\n' 'LIBRARY kernel32.dll' EXPORTS GetFileInformationByHandle GetFileInformationByHandleEx CloseHandle GetLastError > "$d/kernel32.def"
for name in ntdll kernel32; do
    llvm-dlltool -m i386:x86-64 -d "$d/$name.def" -l "$d/$name.lib"
done
for src in "$abi/fs_nt.c" shared/fs_nt_driver.c; do
    name=$(basename "$src" .c)
    clang --target=x86_64-pc-windows-msvc -std=c11 -O3 -ffp-contract=off -ffreestanding \
        -DLASER_FREESTANDING -I "$abi" -c "$src" -o "$d/$name.obj"
done
lld-link /timestamp:0 /dll /noentry /nodefaultlib /machine:x64 /export:fs_nt_run /export:fs_nt_issue \
    /export:laser_fs_nt_begin /export:laser_fs_nt_complete /export:laser_fs_nt_take \
    /export:laser_fs_nt_reply /export:laser_fs_nt_toolchain /export:laser_fs_nt_validate \
    "/out:$d/fs_nt.dll" "$d/fs_nt.obj" "$d/fs_nt_driver.obj" "$d/ntdll.lib" "$d/kernel32.lib"
llvm-readobj --coff-imports --coff-exports "$d/fs_nt.dll" > "$d/imports.txt"
for sym in NtCreateFile RtlNtStatusToDosError GetFileInformationByHandle GetFileInformationByHandleEx CloseHandle GetLastError; do
    grep -q "Symbol: $sym " "$d/imports.txt"
done
for sym in fs_nt_run fs_nt_issue laser_fs_nt_begin laser_fs_nt_complete laser_fs_nt_take laser_fs_nt_reply laser_fs_nt_toolchain laser_fs_nt_validate; do
    grep -q "Name: $sym$" "$d/imports.txt"
done
echo "Win64 driver linked"
