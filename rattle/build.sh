#!/bin/bash
# Builds a program with the unofficial Windows port of Rattle. Run it as root in WSL:
#   wsl -d Ubuntu-24.04 -u root -- bash ../diskmap/rattle/build.sh diskmap|compare|langbench [LEVEL]
# The port's compiler is built here from its sources by the official compiler. Nobody has reviewed all of those sources,
# so it runs with no network, no Windows drives and no home folder. It sees a copy of the program's sources, and can
# write only to its output folder. RATTLE_KIT names another kit.
set -euo pipefail
PROGRAM=${1:-diskmap}
LEVEL=${2--O3}
KIT=${RATTLE_KIT:-~/lab/port/kit}
PROJECT=$(cd "$(dirname "$0")/.." && pwd)
WORK=$(mktemp -d /var/tmp/rattle-build.XXXXXX)
trap 'rm -rf "$WORK"' EXIT
mkdir "$WORK/job" "$WORK/out"

# for_target TARGET FILE: names the target in a crate's root. Rust has no such line, so only the copy gets it.
for_target() { sed -i -e "1i #![targets(\"$1\")]" -e "/^#!\[targets/d" "$2"; }

case $PROGRAM in
diskmap)
  cp -r "$PROJECT/src" "$PROJECT/rattle/layout" "$WORK/job/"
  for_target x86_64-windows "$WORK/job/src/main.rs"
  for_target x86_64-windows "$WORK/job/layout/src/lib.rt"
  ;;
newmap)
  cp -r "$PROJECT/rattle/diskmap" "$PROJECT"/rattle/{disk,scan} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/diskmap/src/main.rt"
  for crate in disk scan; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
compare)
  cp -r "$PROJECT/rattle/compare" "$PROJECT/rattle/pictures" "$WORK/job/"
  for_target x86_64-windows "$WORK/job/compare/src/main.rt"
  for_target x86_64-windows "$WORK/job/pictures/src/lib.rt"
  ;;
langbench)
  mkdir "$WORK/out/langbench"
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
  ;;
*) echo "usage: build.sh diskmap|compare|langbench [LEVEL]" >&2; exit 2 ;;
esac

cat > "$WORK/job/run.sh" <<'EOF'
program=$1 level=$2 crates=core,os,access,global,alloc,heap,std libraries=()
for crate in ${crates//,/ }; do libraries+=("$crate=/kit/lib/$crate.rti"); done

# build TARGET OUTPUT CRATES CRATE...: CRATES are the names below the program that count as libraries.
build() {
  local start=$EPOCHREALTIME
  /kit/rattle build --unproved $level --target "$1" --crate-name "$program" --output "/out/$2" \
    --library-crates "$crates,$3" "${libraries[@]}" "${@:4}" || exit
  awk -v a="$start" -v b="$EPOCHREALTIME" -v name="$2" 'BEGIN { printf "%s: built in %.2f s\n", name, b - a }'
}

if [ "$program" = diskmap ]; then
  build x86_64-windows diskmap-rattle.exe layout,windows layout=/job/layout/src/lib.rt,core,std \
    windows=/kit/windows/src/lib.rt,core,std diskmap=/job/src/main.rs,core,std,layout,windows
elif [ "$program" = newmap ]; then
  build x86_64-windows diskmap-new.exe disk,scan,windows disk=/job/disk/src/lib.rt,core,std \
    scan=/job/scan/src/lib.rt,core,std,disk windows=/kit/windows/src/lib.rt,core,std \
    newmap=/job/diskmap/src/main.rt,core,std,disk,scan,windows
elif [ "$program" = compare ]; then
  build x86_64-windows compare.exe pictures,windows pictures=/job/pictures/src/lib.rt,core,std \
    windows=/kit/windows/src/lib.rt,core,std compare=/job/compare/src/main.rt,core,std,pictures,windows
else
  for job in /job/*checked; do
    name=${job##*/} system=${name%-*} end=
    [ "$system" = windows ] && end=.exe
    build x86_64-$system "langbench/rattle-${name#*-}$end" kernels kernels="$(ls "$job"/lib.r?)",core,std \
      langbench="$job/main.rs",core,std,kernels
  done
fi
EOF
chmod -R a+rX "$WORK"; find "$WORK/out" -type d -exec chmod 777 {} +

systemd-run --wait --pipe --collect --quiet \
  -p User=nobody -p Group=nogroup -p NoNewPrivileges=yes -p CapabilityBoundingSet= \
  -p PrivateNetwork=yes -p RestrictAddressFamilies=AF_UNIX -p PrivateTmp=yes -p PrivateDevices=yes \
  -p ProtectSystem=strict -p ProtectHome=tmpfs -p "InaccessiblePaths=/mnt /run/WSL" \
  -p ProtectKernelTunables=yes -p ProtectKernelModules=yes -p ProtectControlGroups=yes \
  -p MemoryMax=3G -p MemorySwapMax=0 -p TasksMax=128 -p RuntimeMaxSec=100 \
  -p "BindReadOnlyPaths=$KIT:/kit $WORK/job:/job" -p "BindPaths=$WORK/out:/out" \
  /bin/bash /job/run.sh "$PROGRAM" "$LEVEL"
mkdir -p "$PROJECT/out"
cp -r "$WORK/out/." "$PROJECT/out/"
