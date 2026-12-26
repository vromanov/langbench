#!/bin/bash
# Builds the Rattle side of `langbench`, for Windows and for Linux, with the unofficial Windows port of Rattle.
# `coil exe` builds every other program on Windows. It can't build this one, whose sources end in .rs.
# Run it as root in WSL, from the folder of the repository:
#   wsl -d Ubuntu-24.04 -u root -- bash rattle/build.sh [LEVEL]
# The port's compiler is built here from its sources by the official compiler. Nobody has reviewed all of those sources,
# so it runs with no network, no Windows drives and no home folder. It sees a copy of the sources, and can write only to
# its output folder. RATTLE_KIT names another kit, OUT another output folder.
set -euo pipefail
LEVEL=${1--O3}
KIT=${RATTLE_KIT:-~/lab/port-main/kit}
PROJECT=$(cd "$(dirname "$0")/.." && pwd)
OUT=${OUT:-$PROJECT/out}
WORK=$(mktemp -d /var/tmp/rattle-build.XXXXXX)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/job" "$WORK/out/langbench"

# for_target TARGET FILE: names the target in a crate's root. Rust has no such line, so only the copy gets it.
for_target() { sed -i -e "1i #![targets(\"$1\")]" -e "/^#!\[targets/d" "$2"; }

for system in windows linux; do
  for kind in checked unchecked; do
    job=$WORK/job/$system-$kind
    mkdir "$job"
    cp "$PROJECT/langbench/src/main.rs" "$job/main.rs"
    if [ $kind = checked ]; then
      # A file that ends in .rs is in the Rust dialect, which checks indices and overflow.
      cp "$PROJECT/langbench/kernels/src/lib.rs" "$job/lib.rs"
    else
      sed 's|^//@rattle ||' "$PROJECT/langbench/kernels/src/lib.rs" > "$job/lib.rt"
    fi
    for_target x86_64-$system "$job/main.rs"
    for_target x86_64-$system "$job"/lib.r?
  done
done

cat > "$WORK/job/run.sh" <<'EOF'
level=$1 crates=core,os,access,global,alloc,heap,std libraries=()
for crate in ${crates//,/ }; do libraries+=("$crate=/kit/lib/$crate.rti"); done
for job in /job/*checked; do
  name=${job##*/} system=${name%-*} end= start=$EPOCHREALTIME
  [ "$system" = windows ] && end=.exe
  output=langbench/rattle-${name#*-}$end
  /kit/rattle build --unproved $level --target "x86_64-$system" --crate-name langbench --output "/out/$output" \
    --library-crates "$crates,kernels" "${libraries[@]}" kernels="$(ls "$job"/lib.r?)",core,std \
    langbench="$job/main.rs",core,std,kernels || exit
  awk -v a="$start" -v b="$EPOCHREALTIME" -v name="$output" 'BEGIN { printf "%s: built in %.2f s\n", name, b - a }'
done
EOF
chmod -R a+rX "$WORK"; find "$WORK/out" -type d -exec chmod 777 {} +

systemd-run --wait --pipe --collect --quiet \
  -p User=nobody -p Group=nogroup -p NoNewPrivileges=yes -p CapabilityBoundingSet= \
  -p PrivateNetwork=yes -p RestrictAddressFamilies=AF_UNIX -p PrivateTmp=yes -p PrivateDevices=yes \
  -p ProtectSystem=strict -p ProtectHome=tmpfs -p "InaccessiblePaths=/mnt /run/WSL" \
  -p ProtectKernelTunables=yes -p ProtectKernelModules=yes -p ProtectControlGroups=yes \
  -p MemoryMax=3G -p MemorySwapMax=0 -p TasksMax=128 -p RuntimeMaxSec=100 \
  -p "BindReadOnlyPaths=$KIT:/kit $WORK/job:/job" -p "BindPaths=$WORK/out:/out" \
  /bin/bash /job/run.sh "$LEVEL"
mkdir -p "$OUT"
cp -r "$WORK/out/." "$OUT/"
