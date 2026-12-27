# langbench

Seven small tasks, each in Rust and in Rattle from one source file, timed: what does the language cost?

```
> .\out\langbench\rattle-checked.exe collatz
check 277182070
work_us 343558
```

`check` depends on the result, so all versions have to print the same. `work_us` is the time of the work alone, in
microseconds.

[Rattle](https://github.com/anthropics/rattle) is a Rust-like language whose **promises**, what a function asks for
and what is true afterwards, a build can prove. **This benchmark proves nothing**: it measures the speed of the code.

| Task | `rust-usual` | `rust-mimalloc` | `rust-checked` | `rattle-checked` | `rattle-unchecked` |
|---|---|---|---|---|---|
| `hash` | 35 | 35 | 35 | 35 | 35 |
| `collatz` | 189 | 189 | 372 | 332 | 197 |
| `sort` | 663 | 666 | 677 | 677 | 673 |
| `table` | 638 | 626 | 611 | 633 | 617 |
| `trees` | 610 | 97 | 628 | 113 | 115 |
| `matrix` | 39 | 37 | 38 | 39 | 38 |
| `locks` | 394 | 396 | 420 | 121 | 119 |

Milliseconds, the middle of 15 runs, on a Windows 11 desktop computer with an AMD Ryzen 9 9950X (16 cores, 32
threads). The computer was busy with other work, at about 100% load. Single runs of `table`, `trees` and `matrix`
differed by up to 2 times, so **a difference under 20% means nothing here**.

## What you can do with it

| You want to | Do this |
|---|---|
| time one task in one language | `.\out\langbench\rattle-checked.exe sort` |
| time all tasks in all versions | the loop under [Run them all](#run-them-all) |
| time the matrix product at another size | `.\out\langbench\rust-usual.exe matrix 256` |
| read what is timed | [`langbench/kernels/src/lib.rs`](langbench/kernels/src/lib.rs) |
| check that the sort sorts | `cargo test -p kernels` |
| try the older disk map in Rust | [The disk map in Rust](#the-disk-map-in-rust) |

## What is compared

| Version | Indices checked | Overflow checked | Memory allocator |
|---|---|---|---|
| `rust-usual`, Rust's default | yes | no | the system's |
| `rust-mimalloc` | yes | no | mimalloc, which Rattle's allocator is designed after |
| `rust-checked` | yes | yes | the system's |
| `rattle-checked`, the Rust dialect of Rattle | yes | yes | Rattle's |
| `rattle-unchecked`, plain Rattle | no | no | Rattle's |

Plain Rattle checks nothing while it runs, because in a proved program a proof shows that no index is wrong. There is
no such proof here.

The seven tasks:

| Task | What it loads |
|---|---|
| `hash` | integers and one long loop over memory |
| `collatz` | additions, multiplications and branches, no memory |
| `sort` | a quicksort of 10 million numbers |
| `table` | memory at random places: a hash table with 5 million keys |
| `trees` | many small objects: builds a tree, counts it and frees it |
| `matrix` | floating point: the product of two matrices of 768 x 768 |
| `locks` | 16 threads that count under one lock. It also tests the standard library and the system |

The algorithms are in one file, which is Rust, the Rust dialect of Rattle and plain Rattle at once. For plain Rattle
the option `--plain` takes the mark `//@rattle ` off the lines that start with it. Only `locks` uses the standard
library.

## How to read the table

Compare two columns that differ in one thing:

| Compare | What differs | In the table above |
|---|---|---|
| `rust-usual` and `rust-checked` | overflow checks | `collatz` takes twice as long with them |
| `rust-usual` and `rust-mimalloc` | the allocator | `trees` takes a sixth with mimalloc |
| `rust-checked` and `rattle-checked` | the language and its allocator, with the same checks | close, except `trees` (allocator) and `locks` |
| `rattle-checked` and `rattle-unchecked` | all checks | `collatz` takes about 40% less without them |

`trees` compares allocators more than languages. `locks` compares the lock of each standard library with the system.
Why Rattle's is faster was not looked into.

## The same tasks in Blood

[Blood](https://blood-lang.org) is another young language with checks built in. The folder `blood/` has the seven tasks
in it, written after `langbench/kernels/src/lib.rs` line by line. They print the same `check`.

| Task | `blood-checked` | `blood-wrap` | `rust-usual` | `rust-mimalloc` | `rust-checked` | `rattle-checked` | `rattle-unchecked` |
|---|---|---|---|---|---|---|---|
| `hash` | 36 | 36 | 35 | 34 | 34 | 34 | 34 |
| `collatz` | 368 | 190 | 191 | 192 | 380 | 333 | 195 |
| `sort` | 689 | 697 | 656 | 672 | 669 | 675 | 664 |
| `table` | 582 | 561 | 579 | 582 | 608 | 590 | 560 |
| `trees` | 153 | 131 | 555 | 90 | 589 | 106 | 104 |
| `matrix` | 43 | 43 | 38 | 37 | 38 | 37 | 38 |
| `locks` | 410 | 408 | 394 | 383 | 406 | 129 | 124 |

Milliseconds, the middle of 9 runs in turns with Blood 0.0.25 and LLVM 21.1.8, on the same computer, 60 to 100%
busy. **A difference under 20% means nothing here either.** `blood-checked` is Blood as it comes: it checks indices
and overflow, so compare it with `rust-checked` and `rattle-checked`. `blood-wrap` has `@overflow(wrap)` before each
function in `kernels.blood`, so compare it with `rust-usual`. All of them use AVX2.

To build it, take `blood-0.0.25-windows-x86_64.zip` from
[its releases](https://github.com/anomalyco/blood/releases/tag/v0.0.25) and `clang.exe` with `lld-link.exe` from
[LLVM](https://github.com/llvm/llvm-project/releases). With both `bin` folders in `PATH`:

```
cd blood
blood build --release langbench.main -o ..\out\langbench\blood-checked.exe
```

Blood changes with each release and promises no compatibility before 1.0, so a newer one can refuse these files.

## Get started

You need:

- Windows 11, 64-bit, and a processor with AVX2,
- Git,
- Rust with the MSVC toolchain and the Visual Studio build tools (tried with Rust 1.96),
- `coil` with its toolchain, from [rattle-coil](https://github.com/vromanov/rattle-coil), for the Rattle versions,
- about 250 MB of disk. Each build takes seconds.

**`coil` has no release yet**, and building it takes a copy of `coil.exe`, so today only people who have one can
build the Rattle versions. The Rust versions need only Rust: without `coil`, leave out its two lines below and make
the folder `out\langbench` yourself. There is no release of this repository: it is source only.

In PowerShell:

```
git clone https://github.com/vromanov/langbench
cd langbench
coil exe langbench out/langbench/rattle-checked.exe
coil exe langbench out/langbench/rattle-unchecked.exe --plain
cargo build --profile usual -p langbench
copy target\usual\langbench.exe out\langbench\rust-usual.exe
cargo build --profile usual -p langbench --features mimalloc
copy target\usual\langbench.exe out\langbench\rust-mimalloc.exe
cargo build --release -p langbench
copy target\release\langbench.exe out\langbench\rust-checked.exe
.\out\langbench\rattle-checked.exe collatz
```

`coil exe` ends with `built in` and the seconds, and the last command prints `check 277182070` and the time. Run
`cargo` from the folder of the repository: it reads `.cargo/config.toml` from there, and the build stops without it.

## Run them all

```
$versions = 'rust-usual', 'rust-mimalloc', 'rust-checked', 'rattle-checked', 'rattle-unchecked'
foreach ($task in 'hash', 'collatz', 'sort', 'table', 'trees', 'matrix', 'locks') {
    foreach ($version in $versions) { "$task $version"; & ".\out\langbench\$version.exe" $task }
}
```

One round says little. Run several, take the middle of each, and keep the computer quiet.

`langbench TASK [SIZE]` is the whole command line. Only `matrix` takes a size.

## Linux

```
coil exe langbench out/langbench/rattle-checked --target x86_64-linux
coil exe langbench out/langbench/rattle-unchecked --plain --target x86_64-linux
bash langbench/build_linux.sh
```

The first two build on Windows. The script builds the Rust versions on Linux. Nothing was timed on Linux here. The
history of the repository has an older build script for the Rattle side: its programs inline differently, so don't
mix timings of the two.

## The disk map in Rust

`src/`, `layout/` and `windows/` are the disk map that the one in Rattle,
[diskmap](https://github.com/vromanov/diskmap), was compared with. It is finished and not updated.

```
cargo build --release
.\target\release\diskmap.exe FOLDER
```

It opens a map of the folder. Always name one: without it, it reads all of `C:\`. It also has two commands without a
window. The program is built for windows, so pipe its output:

```
> .\target\release\diskmap.exe --scan FOLDER | Out-Host
folders 4
files 5
bytes 13100000
unreadable 0
scan_us 887
sum_us 1
```

```
> .\target\release\diskmap.exe --layout 100000 10 | Out-Host
check 5936510191277990367
found 539367
cut_us 29931
find_us 226
found_down 539367
find_down_us 17
```

`--scan FOLDER [THREADS]` prints totals and times. `--layout COUNT ROUNDS` cuts a window into `COUNT` rectangles,
`ROUNDS` times. A third word `zeros` gives sizes of 0 before a single 1.

## What is proved, and what isn't

Nothing is proved. The Rattle builds check no proof, and the source holds no promise. So the speed of
`rattle-unchecked` comes without the guarantee that plain Rattle is meant to give: a wrong index there is not caught.

## Limits

- Timed on one computer, busy at that time. Never timed on Linux or on a quiet computer.
- One size for each task, except `matrix`.
- The script `build_linux.sh` was not run here.
- The disk map in Rust has known weak spots: a sum of sizes can overflow, a count of nodes or names above 2^32 is cut
  off, and building a path has no bound.
- Comments in the Rust sources speak of twin files in Rattle. Those are not in this repository.

## Build from source and test

The commands under [Get started](#get-started) build everything that is timed. `cargo test -p kernels` runs 5 tests
of the sort.

## Help, contributing, license

- Questions, bugs and ideas: open an issue. Maintained by [@vromanov](https://github.com/vromanov).
- [CONTRIBUTING.md](CONTRIBUTING.md), [code of conduct](CODE_OF_CONDUCT.md), [security](SECURITY.md).
- [Apache License 2.0](LICENSE).

## The other repositories

- [rattle-coil](https://github.com/vromanov/rattle-coil): `coil`, which proves and builds Rattle code on Windows.
- [rattle-base](https://github.com/vromanov/rattle-base): proved libraries for any program.
- [rattle-gui](https://github.com/vromanov/rattle-gui): an engine for windows with proved parts.
- [gui-hands](https://github.com/vromanov/gui-hands): works a window without a person, for tests.
- [diskmap](https://github.com/vromanov/diskmap): shows what fills a disk.
- [rattle-windows](https://github.com/vromanov/rattle-windows): the Rattle prover and compiler for Windows.
