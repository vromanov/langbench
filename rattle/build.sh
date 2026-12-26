#!/bin/bash
# Builds a program with the unofficial Windows port of Rattle. Run it as root in WSL:
#   wsl -d Ubuntu-24.04 -u root -- bash ../diskmap/rattle/build.sh diskmap|gallery|listing_probe|volume_probe|pipe_probe|store_probe|compare|hands|bench|langbench [LEVEL]
# The port's compiler is built here from its sources by the official compiler. Nobody has reviewed all of those sources,
# so it runs with no network, no Windows drives and no home folder. It sees a copy of the program's sources, and can
# write only to its output folder. RATTLE_KIT names another kit.
set -euo pipefail
PROGRAM=${1:-diskmap}
LEVEL=${2--O3}
KIT=${RATTLE_KIT:-~/lab/port-main/kit}
PROJECT=$(cd "$(dirname "$0")/.." && pwd)
# OUT names another folder when the current program is running and its exe is locked.
OUT=${OUT:-$PROJECT/out}
WORK=$(mktemp -d /var/tmp/rattle-build.XXXXXX)
trap 'rm -rf "$WORK"' EXIT
mkdir "$WORK/job" "$WORK/out"

# for_target TARGET FILE: names the target in a crate's root. Rust has no such line, so only the copy gets it.
for_target() { sed -i -e "1i #![targets(\"$1\")]" -e "/^#!\[targets/d" "$2"; }

# `helper_test` is a second program in the folder of `diskmap`, with the same libraries.
ROOT=main.rt
NAME=diskmap-rattle.exe
CRATE=$PROGRAM
if [ "$PROGRAM" = helper_test ]; then
  PROGRAM=diskmap ROOT=helper_test.rt NAME=helper_test.exe CRATE=helper_test
fi
# The gallery's program is a crate of its own name, beside the library `gallery`.
if [ "$1" = gallery ]; then
  CRATE=gallery_exe
fi

case $PROGRAM in
diskmap)
  cp -r "$PROJECT/rattle/diskmap" "$PROJECT"/rattle/{animation,buffer,disk,draw,engine,handover,history,kept,layout,lent,listing,made,made_disk,map,ntfs,pipe,rights,scan,scene,shell,steps,store,switch,translate,volume,window,words} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/diskmap/src/main.rt"
  for_target x86_64-windows "$WORK/job/diskmap/src/helper_test.rt"
  for crate in animation buffer disk draw engine handover history kept layout listing made made_disk map ntfs pipe rights scan scene steps store switch translate volume window words; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
gallery)
  cp -r "$PROJECT"/rattle/{gallery_exe,gallery,animation,buffer,button,draw,engine,flow,layout,lent,list,listbox,scene,shell,steps,switch,translate,disk,scan,window,words} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/gallery_exe/src/main.rt"
  for crate in gallery animation buffer button disk draw engine flow layout list listbox scan scene steps switch translate window words; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
listing_probe)
  cp -r "$PROJECT"/rattle/{listing_probe,listing,disk,scan,steps,translate} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/listing_probe/src/main.rt"
  for crate in disk listing scan steps translate; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
volume_probe)
  cp -r "$PROJECT"/rattle/{volume_probe,volume,steps} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/volume_probe/src/main.rt"
  for crate in steps volume; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
store_probe)
  cp -r "$PROJECT"/rattle/{store_probe,store,history,kept,handover,disk,steps} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/store_probe/src/main.rt"
  for crate in disk handover history kept steps store; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
made_check)
  cp -r "$PROJECT"/rattle/{made_check,made_disk,made,disk,listing,scan,steps,translate} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/made_check/src/main.rt"
  for crate in disk listing made made_disk scan steps translate; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
pipe_probe)
  cp -r "$PROJECT"/rattle/{pipe_probe,pipe,steps} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/pipe_probe/src/main.rt"
  for crate in pipe steps; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
  ;;
compare)
  cp -r "$PROJECT"/rattle/{compare,driver,pictures,steps} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/compare/src/main.rt"
  for_target x86_64-windows "$WORK/job/pictures/src/lib.rt"
  for_target x86_64-windows "$WORK/job/steps/src/lib.rt"
  ;;
hands)
  cp -r "$PROJECT"/rattle/{hands,driver,pictures,steps} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/hands/src/main.rt"
  for_target x86_64-windows "$WORK/job/pictures/src/lib.rt"
  for_target x86_64-windows "$WORK/job/steps/src/lib.rt"
  ;;
bench)
  cp -r "$PROJECT"/rattle/{bench,driver,measure,pictures,steps} "$WORK/job/"
  for_target x86_64-windows "$WORK/job/bench/src/main.rt"
  for crate in measure pictures steps; do for_target x86_64-windows "$WORK/job/$crate/src/lib.rt"; done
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
*) echo "usage: build.sh diskmap|gallery|helper_test|made_check|listing_probe|volume_probe|pipe_probe|store_probe|compare|bench|langbench [LEVEL]" >&2; exit 2 ;;
esac

cat > "$WORK/job/run.sh" <<'EOF'
program=$1 level=$2 root=$3 name=$4 top=$5 crates=core,os,access,global,alloc,heap,std libraries=()
for crate in ${crates//,/ }; do libraries+=("$crate=/kit/lib/$crate.rti"); done

# What `pipe` declares as `extern` functions.
pipe_dll=(--dll "kernel32.dll:CreateNamedPipeW,CreateEventW,CloseHandle,GetLastError,WaitForSingleObject,ConnectNamedPipe,ReadFile,GetOverlappedResult,CancelIoEx,GetNamedPipeClientProcessId,GetNamedPipeServerProcessId,OpenProcess,QueryFullProcessImageNameW,CreateFileW,WriteFile,GetProcessId,GetExitCodeProcess"
  --dll bcrypt.dll:BCryptGenRandom --dll ole32.dll:CoInitializeEx --dll shell32.dll:ShellExecuteExW)

# build TARGET OUTPUT CRATES CRATE...: CRATES are the names below the program that count as libraries.
build() {
  local start=$EPOCHREALTIME
  /kit/rattle build --unproved $level --target "$1" --crate-name "$top" --output "/out/$2" \
    --library-crates "$crates,$3" "${libraries[@]}" "${@:4}" || exit
  awk -v a="$start" -v b="$EPOCHREALTIME" -v name="$2" 'BEGIN { printf "%s: built in %.2f s\n", name, b - a }'
}

if [ "$program" = diskmap ]; then
  # `listing`, `volume` and `pipe` declare these as `extern` functions, so the .exe imports them from this DLL.
  build x86_64-windows "$name" animation,buffer,disk,draw,engine,handover,history,kept,layout,lent,listing,made,made_disk,map,ntfs,pipe,rights,scan,scene,shell,steps,store,switch,translate,volume,window,windows,words \
    --dll "kernel32.dll:CreateFileW,GetFileInformationByHandleEx,GetFinalPathNameByHandleW,GetVolumeInformationByHandleW,GetDriveTypeW,GetLastError,CloseHandle,ReadFile,GetOverlappedResult,CreateEventW,GetVolumeInformationW" "${pipe_dll[@]}" steps=/job/steps/src/lib.rt,core,std \
    animation=/job/animation/src/lib.rt,core,std,steps buffer=/job/buffer/src/lib.rt,core,std,steps \
    disk=/job/disk/src/lib.rt,core,std,steps layout=/job/layout/src/lib.rt,core,std,steps words=/job/words/src/lib.rt,core,std,buffer,steps \
    draw=/job/draw/src/lib.rt,core,std,buffer,layout,words,steps engine=/job/engine/src/lib.rt,core,std,animation,buffer,draw,layout,steps \
    ntfs=/job/ntfs/src/lib.rt,core,std,disk,steps \
    handover=/job/handover/src/lib.rt,core,std,disk,steps \
    kept=/job/kept/src/lib.rt,core,std,disk,handover,steps history=/job/history/src/lib.rt,core,std,steps store=/job/store/src/lib.rt,core,std,disk,history,kept,steps rights=/job/rights/src/lib.rt,core,std,handover,steps \
    scene=/job/scene/src/lib.rt,core,std,steps window=/job/window/src/lib.rt,core,std,scene,steps \
    switch=/job/switch/src/lib.rt,core,std,buffer,draw,layout,scene,window,steps \
    scan=/job/scan/src/lib.rt,core,std,disk,steps \
    map=/job/map/src/lib.rt,core,std,buffer,disk,draw,engine,layout,rights,switch,words,steps \
    translate=/job/translate/src/lib.rt,core,std,disk,scan,steps \
    listing=/job/listing/src/lib.rt,core,std,disk,scan,translate,steps \
    volume=/job/volume/src/lib.rt,core,std,steps pipe=/job/pipe/src/lib.rt,core,std,steps \
    made=/job/made/src/lib.rt,core,std,disk,steps made_disk=/job/made_disk/src/lib.rt,core,std,disk,listing,made,scan,steps,translate \
    windows=/kit/windows/src/lib.rt,core,std lent=/job/lent/src/lib.rt,core,std,translate,windows,steps \
    shell=/job/shell/src/lib.rt,core,std,draw,engine,layout,lent,steps \
    "$top=/job/diskmap/src/$root,core,std,disk,draw,engine,handover,kept,lent,listing,made,made_disk,map,ntfs,pipe,rights,scan,shell,store,translate,volume,windows,steps"
elif [ "$program" = gallery ]; then
  build x86_64-windows gallery.exe animation,buffer,button,disk,draw,engine,flow,gallery,layout,list,listbox,lent,scan,scene,shell,steps,switch,translate,window,windows,words \
    steps=/job/steps/src/lib.rt,core,std animation=/job/animation/src/lib.rt,core,std,steps buffer=/job/buffer/src/lib.rt,core,std,steps \
    layout=/job/layout/src/lib.rt,core,std,steps words=/job/words/src/lib.rt,core,std,buffer,steps \
    draw=/job/draw/src/lib.rt,core,std,buffer,layout,words,steps engine=/job/engine/src/lib.rt,core,std,animation,buffer,draw,layout,steps \
    flow=/job/flow/src/lib.rt,core,std,layout,steps scene=/job/scene/src/lib.rt,core,std,steps window=/job/window/src/lib.rt,core,std,scene,steps \
    switch=/job/switch/src/lib.rt,core,std,buffer,draw,layout,scene,window,steps \
    button=/job/button/src/lib.rt,core,std,buffer,draw,layout,steps \
    list=/job/list/src/lib.rt,core,std,steps \
    listbox=/job/listbox/src/lib.rt,core,std,buffer,draw,layout,list,steps \
    gallery=/job/gallery/src/lib.rt,core,std,buffer,button,draw,engine,flow,layout,list,listbox,switch,steps \
    disk=/job/disk/src/lib.rt,core,std,steps scan=/job/scan/src/lib.rt,core,std,disk,steps \
    translate=/job/translate/src/lib.rt,core,std,disk,scan,steps \
    windows=/kit/windows/src/lib.rt,core,std lent=/job/lent/src/lib.rt,core,std,translate,windows,steps \
    shell=/job/shell/src/lib.rt,core,std,draw,engine,layout,lent,steps \
    "$top=/job/gallery_exe/src/main.rt,core,std,draw,gallery,shell,windows,steps"
elif [ "$program" = listing_probe ]; then
  build x86_64-windows listing_probe.exe disk,listing,scan,steps,translate,windows \
    --dll "kernel32.dll:CreateFileW,GetFileInformationByHandleEx,GetFinalPathNameByHandleW,GetVolumeInformationByHandleW,GetDriveTypeW,GetLastError,CloseHandle" \
    steps=/job/steps/src/lib.rt,core,std disk=/job/disk/src/lib.rt,core,std,steps scan=/job/scan/src/lib.rt,core,std,disk,steps \
    translate=/job/translate/src/lib.rt,core,std,disk,scan,steps \
    listing=/job/listing/src/lib.rt,core,std,disk,scan,translate,steps windows=/kit/windows/src/lib.rt,core,std \
    listing_probe=/job/listing_probe/src/main.rt,core,std,disk,listing,scan,windows,steps
elif [ "$program" = volume_probe ]; then
  build x86_64-windows volume_probe.exe steps,volume,windows \
    --dll "kernel32.dll:CreateFileW,ReadFile,GetOverlappedResult,CreateEventW,CloseHandle,GetLastError,GetVolumeInformationW" \
    steps=/job/steps/src/lib.rt,core,std volume=/job/volume/src/lib.rt,core,std,steps windows=/kit/windows/src/lib.rt,core,std \
    volume_probe=/job/volume_probe/src/main.rt,core,std,steps,volume,windows
elif [ "$program" = store_probe ]; then
  build x86_64-windows store_probe.exe disk,handover,history,kept,steps,store,windows \
    steps=/job/steps/src/lib.rt,core,std disk=/job/disk/src/lib.rt,core,std,steps \
    handover=/job/handover/src/lib.rt,core,std,disk,steps kept=/job/kept/src/lib.rt,core,std,disk,handover,steps \
    history=/job/history/src/lib.rt,core,std,steps store=/job/store/src/lib.rt,core,std,disk,history,kept,steps \
    windows=/kit/windows/src/lib.rt,core,std store_probe=/job/store_probe/src/main.rt,core,std,disk,steps,store,windows
elif [ "$program" = made_check ]; then
  build x86_64-windows made_check.exe disk,listing,made,made_disk,scan,steps,translate,windows \
    --dll "kernel32.dll:CreateFileW,GetFileInformationByHandleEx,GetFinalPathNameByHandleW,GetVolumeInformationByHandleW,GetDriveTypeW,GetLastError,CloseHandle" \
    steps=/job/steps/src/lib.rt,core,std disk=/job/disk/src/lib.rt,core,std,steps scan=/job/scan/src/lib.rt,core,std,disk,steps \
    translate=/job/translate/src/lib.rt,core,std,disk,scan,steps \
    listing=/job/listing/src/lib.rt,core,std,disk,scan,translate,steps windows=/kit/windows/src/lib.rt,core,std \
    made=/job/made/src/lib.rt,core,std,disk,steps \
    made_disk=/job/made_disk/src/lib.rt,core,std,disk,listing,made,scan,steps,translate \
    made_check=/job/made_check/src/main.rt,core,std,disk,made,made_disk,scan,steps
elif [ "$program" = pipe_probe ]; then
  build x86_64-windows pipe_probe.exe steps,pipe,windows "${pipe_dll[@]}" \
    steps=/job/steps/src/lib.rt,core,std pipe=/job/pipe/src/lib.rt,core,std,steps windows=/kit/windows/src/lib.rt,core,std \
    pipe_probe=/job/pipe_probe/src/main.rt,core,std,steps,pipe,windows
elif [ "$program" = compare ]; then
  build x86_64-windows compare.exe driver,pictures,steps,windows steps=/job/steps/src/lib.rt,core,std \
    pictures=/job/pictures/src/lib.rt,core,std,steps \
    windows=/kit/windows/src/lib.rt,core,std driver=/job/driver/src/lib.rt,core,std,pictures,windows \
    compare=/job/compare/src/main.rt,core,std,driver,pictures
elif [ "$program" = hands ]; then
  build x86_64-windows hands.exe driver,pictures,steps,windows steps=/job/steps/src/lib.rt,core,std \
    pictures=/job/pictures/src/lib.rt,core,std,steps \
    windows=/kit/windows/src/lib.rt,core,std driver=/job/driver/src/lib.rt,core,std,pictures,windows \
    hands=/job/hands/src/main.rt,core,std,driver,pictures
elif [ "$program" = bench ]; then
  build x86_64-windows bench.exe driver,measure,pictures,steps,windows steps=/job/steps/src/lib.rt,core,std \
    pictures=/job/pictures/src/lib.rt,core,std,steps \
    windows=/kit/windows/src/lib.rt,core,std driver=/job/driver/src/lib.rt,core,std,pictures,windows \
    measure=/job/measure/src/lib.rt,core,std bench=/job/bench/src/main.rt,core,std,driver,measure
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
  /bin/bash /job/run.sh "$PROGRAM" "$LEVEL" "$ROOT" "$NAME" "$CRATE"
mkdir -p "$OUT"
cp -r "$WORK/out/." "$OUT/"
