#!/bin/bash
# Builds out/diskmap-rattle.exe with the unofficial Windows port of Rattle. Run it as root in WSL:
#   wsl -d Ubuntu-24.04 -u root -- bash ../diskmap/rattle/build.sh [LEVEL]
# The port's compiler is a binary that nobody has reviewed, so it runs with no network, no Windows drives and no
# home folder. It sees a copy of the sources, and can write only to its output folder.
set -euo pipefail
LEVEL=${1--O3}
KIT=${RATTLE_KIT:-~/lab/fork/kit/rattle-windows-kit}
PROJECT=$(cd "$(dirname "$0")/.." && pwd)
WORK=$(mktemp -d /var/tmp/diskmap.XXXXXX)
trap 'rm -rf "$WORK"' EXIT
mkdir "$WORK/job" "$WORK/out"
cp -r "$PROJECT/src" "$PROJECT/rattle/layout" "$WORK/job/"
# The official compiler, which checks the proofs, knows only Linux. No code here depends on the system.
sed -i 's/x86_64-linux/x86_64-windows/' "$WORK/job/layout/src/lib.rt"
# Rust has no such line, so only the copy gets it.
sed -i '1i #![targets("x86_64-windows")]' "$WORK/job/src/main.rs"
chmod -R a+rX "$WORK"; chmod 777 "$WORK/out"

cat > "$WORK/job/run.sh" <<'EOF'
crates=core,os,access,global,alloc,heap,std libraries=()
for crate in ${crates//,/ }; do libraries+=("$crate=/kit/lib/$crate.rti"); done
start=$EPOCHREALTIME
/kit/rattle build --unproved $1 --target x86_64-windows --crate-name diskmap --output /out/diskmap-rattle.exe \
  --library-crates $crates,layout,windows "${libraries[@]}" \
  layout=/job/layout/src/lib.rt,core,std windows=/kit/windows/src/lib.rt,core,std \
  diskmap=/job/src/main.rs,core,std,layout,windows || exit
awk -v a="$start" -v b="$EPOCHREALTIME" 'BEGIN { printf "built in %.2f s\n", b - a }'
EOF

systemd-run --wait --pipe --collect --quiet \
  -p User=nobody -p Group=nogroup -p NoNewPrivileges=yes -p CapabilityBoundingSet= \
  -p PrivateNetwork=yes -p RestrictAddressFamilies=AF_UNIX -p PrivateTmp=yes -p PrivateDevices=yes \
  -p ProtectSystem=strict -p ProtectHome=tmpfs -p "InaccessiblePaths=/mnt /run/WSL" \
  -p ProtectKernelTunables=yes -p ProtectKernelModules=yes -p ProtectControlGroups=yes \
  -p MemoryMax=3G -p MemorySwapMax=0 -p TasksMax=128 -p RuntimeMaxSec=100 \
  -p "BindReadOnlyPaths=$KIT:/kit $WORK/job:/job" -p "BindPaths=$WORK/out:/out" \
  /bin/bash /job/run.sh "$LEVEL"
mkdir -p "$PROJECT/out"
cp "$WORK/out/diskmap-rattle.exe" "$PROJECT/out/"
