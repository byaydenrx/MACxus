#!/bin/zsh
# Builds and runs every account-free test on macOS, all test programs at once.
# The DLC projection host is Linux only (FUSE).
cd "${0:A:h}/.." || exit 1
export TMPDIR="$(cd "${TMPDIR:-/tmp}" && pwd -P)/"   # the credential store refuses symlinked parents (/var)
out=$(mktemp -d)
cargo test --locked --no-default-features --features xodus-cli/msixvc2-stage --workspace \
  --exclude xodus-dlc-projection-host --no-run --message-format=json 2>$out/build.log |
  /usr/bin/python3 -c 'import json,sys
for l in sys.stdin:
    d=json.loads(l)
    if d.get("executable") and d.get("profile",{}).get("test"): print(d["executable"], d["manifest_path"].rsplit("/",1)[0])' > $out/list
[[ -s $out/list ]] || { tail -40 $out/build.log; exit 1 }
while read -r bin dir; do
  ( cd $dir; perl -e '$SIG{INT}="DEFAULT"; alarm 90; exec @ARGV' $bin > $out/${bin:t}.log 2>&1; echo $? > $out/${bin:t}.rc ) &
done < $out/list
wait
bad=0
for rc in $out/*.rc; do
  log=${rc%.rc}.log
  print -r -- "${${rc:t}%-*.rc}: $(command grep '^test result' $log)"
  [[ $(<$rc) == 0 ]] || { bad=1; print "FAILED (exit $(<$rc)): $log"; command grep -E 'FAILED$|panicked at|running for over' $log }
done
exit $bad
