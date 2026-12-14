#!/bin/bash
set -eu
# Rust's GNU target supplies GCC driver arguments. Translate them for LLD
# and substitute the static LLVM runtime for GCC's support libraries.
base="${QUT_MINGW_ROOT:?Set QUT_MINGW_ROOT to the extracted MSYS2 packages}"
host="$(rustc -vV | sed -n 's/^host: //p')"
crt="$base/mingw64/lib"
rt="$base/clang64/lib"
args=()
for arg in "$@"; do
  case "$arg" in
   -lgcc*|-m64|-nodefaultlibs|-fno-use-linker-plugin|-no-pie|-Wl,--disable-auto-image-base) ;;
   -Wl,*) args+=("${arg#-Wl,}");;
   *) args+=("$arg");;
  esac
done
exec "$(rustc --print sysroot)/lib/rustlib/$host/bin/rust-lld" -flavor gnu -m i386pep -L"$crt" "$crt/crt2.o" "${args[@]}" "$rt/libunwind.a" "$rt"/clang/*/lib/windows/libclang_rt.builtins-x86_64.a -ladvapi32 -lshell32 -lmingw32 -lmingwex -lmsvcrt -lkernel32
