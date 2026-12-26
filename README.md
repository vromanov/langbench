# langbench

The same work in Rust and in Rattle, timed: what does the language cost? Beside it is the older disk map in Rust, which the
disk map in Rattle was compared with. Both are finished and not updated any more.

## Example

```
> cargo build --release -p langbench
> target\release\langbench.exe collatz
check 277182070
work_us 362303
```

`check` depends on the result, so both languages have to print the same. `work_us` is the time of the work alone.

Linux programs built by Coil have other inlining than those of the old `rattle/build.sh`, cause unknown, so timings of
the two builds must not be mixed.

Seven tasks need no files and no window: `hash`, `collatz`, `sort`, `table`, `trees`, `matrix` and `locks`. Their algorithms
are in `langbench/kernels/src/lib.rs`, which both languages build. Only `locks` uses the standard library.

| Version | Indices checked | Overflow checked | Memory allocator |
|---|---|---|---|
| `rust-usual`, Rust's default | yes | no | the system's |
| `rust-mimalloc` | yes | no | mimalloc, which Rattle's is designed after |
| `rust-checked` | yes | yes | the system's |
| `rattle-checked`, the Rust dialect | yes | yes | Rattle's |
| `rattle-unchecked`, plain Rattle | no | no | Rattle's |

Plain Rattle needs no checks because its proofs replace them. This build proves nothing yet, so for now its speed comes without that guarantee.

## What is proved

Nothing. The Rattle build checks no proof yet, so its speed comes without that guarantee.

## Who uses it

It uses no other repository. The pictures of `diskmap` were compared with the Rust map's: `compare` of `gui-hands`.

## Commands

`coil exe` of the repository `coil` builds the Rattle side, on Windows. `kernels` is one file for Rust and for Rattle:
`--plain` takes the mark `//@rattle ` off its lines and reads it as plain Rattle.

| Build | Command, from the folder of this repository |
|---|---|
| Rattle, the Rust dialect | `coil exe langbench out/langbench/rattle-checked.exe`, for Linux `.../rattle-checked --target x86_64-linux` |
| Rattle, plain | the same with `rattle-unchecked` and `--plain` |
| Rust, for Windows | `cargo build --profile usual -p langbench`, the same with `--features mimalloc`, and `cargo build --release -p langbench` |
| Rust, for Linux | `bash langbench/build_linux.sh` |
| The disk map in Rust | `cargo build --release`, then `target\release\diskmap.exe FOLDER` |

The script that ran all versions in turns is in the history of git, before 2026-12-25. How to build, prove and stay fast in
Rattle: see the repository `coil`.
