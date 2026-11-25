#!/usr/bin/env bash
# Prints lines FROM..TO of a decompile with shared_ptr refcount and declaration noise removed.
# Usage: tools/clean.sh FILE FROM TO
sed -n "$2,$3p" "$1" | grep -v '^\s*$' \
  | grep -vE 'LOCK\(\)|UNLOCK\(\)|piVar[0-9]* = |iVar[0-9]+ = \*piVar|\*piVar[0-9]* = \*piVar|security_check_cookie|DAT_1403f19c0 \^' \
  | grep -vE '^\s*(undefined[0-9]*|longlong|int|uint|float|double|char|code|ulonglong|bool|byte)[ *]+[A-Za-z_0-9]+( \[[0-9]+\])?;$' \
  | perl -0pe 's/\n\s*if \(\(int\)lVar\d+ == 1\) \{\n\s*\(\*\*\(code \*\*\)\*\w+\)\(\w+\);\n\s*if \(iVar\d+ == 1\) \{\n\s*\(\*\*\(code \*\*\)\(\*\w+ \+ 8\)\)\(\w+\);\n\s*\}\n\s*\}/ [rc-release]/g'
