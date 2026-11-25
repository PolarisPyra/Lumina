#!/usr/bin/env bash
# Like clean.sh, and also drops the remaining shared_ptr bookkeeping lines.
# Usage: tools/clean2.sh FILE FROM TO
"$(dirname "$0")/clean.sh" "$1" "$2" "$3" \
  | grep -vE 'rc-release|^\s*plVar[0-9]+ = plVar[0-9]+ \+ 1;$|^\s*lVar[0-9]+ = \*plVar[0-9]+;$|\(int\)plVar[0-9]+\[1\] \+ 1;|\*\(int \*\)plVar[0-9]+ = \(int\)\*plVar[0-9]+ \+ -1;|\(\*\*\(code \*\*\)\(?\*plVar[0-9]+( \+ 8\))?\)\(plVar[0-9]+\);'
