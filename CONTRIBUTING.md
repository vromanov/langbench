# Contributing

Thank you for looking. A contribution is under the [Apache License 2.0](LICENSE), the license of the repository, as
its section 5 says. There is no other agreement to sign. Everyone who takes part follows the
[code of conduct](CODE_OF_CONDUCT.md).

For a bug or an idea, open an issue. For a change larger than a fix, open the issue first, so that we agree on what
it has to do.

## Build and test

The [README](README.md#get-started) has the commands for each version.

```
cargo test -p kernels
```

## Rules

- A task is in `langbench/kernels/src/lib.rs`, and all versions build that file. Don't write a second body of a task
  for one language.
- The line `//@rattle ` marks what only plain Rattle reads.
- All versions of a task print the same `check`. A change that breaks this is a bug.
- A number in a document comes with the machine it was measured on, its load and the number of runs.
- The disk map in Rust (`src/`, `layout/`, `windows/`) is finished. Fix only what stops its build.
- No path of your computer goes into a file.

## The flow

- `main` always builds.
- Work on a short branch named `area/what`, such as `bench/strings`.
- The first line of a commit is `area: what it does`, in the imperative, at most 72 characters. The body says why.
- A pull request with passing checks is merged by squash, and the branch is deleted.
- Outside contributors work in a fork.

GitHub gives a free account no branch rules for a private repository, so while this repository is private the flow
is kept by hand. Once it is public, the maintainer turns the rules on with one command:

```
gh api repos/{owner}/{repo}/rulesets --method POST --input .github/ruleset.json
```

## A pull request needs

- `cargo test -p kernels` passes,
- the five builds work, and print the same `check` for each task,
- a line in [CHANGELOG.md](CHANGELOG.md) under `Unreleased`, if a user notices the change.

## Versions and releases

Versions follow [Semantic Versioning](https://semver.org/), from `0.1.0`. A release is source only: a pull request
sets the version and moves the lines of `Unreleased` under it in the changelog, and after the merge the maintainer
tags `main` with `vX.Y.Z`.
