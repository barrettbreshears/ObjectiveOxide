# Contributing to Objective Oxide

The goal for the first production release is to run the compiler, runtime,
server and package tools without Rust. Today the default launcher still uses
the Rust bootstrap engine. The [finish plan](docs/finish-plan.md) explains
the remaining work. Its dated results describe particular source revisions,
and paths under `build/` and `/tmp/` refer to local evidence.

## Choose one change

- **New here?** Start with a [good first issue](https://github.com/barrettbreshears/ObjectiveOxide/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22).
  Try running an example and tracing its expected output in [the core harness](harnesses/core.ooxh).
- **Compiler work** starts in [compiler/ooxc.oox](compiler/ooxc.oox).
  Compare the [Result and try cases](docs/native-result-gap.md) with
  [the reference tests](bootstrap/engine/src/compiler_condition_pass_tests.rs).
- **Performance work** starts with the [entry measurements](docs/next-chats-todo.md)
  and [experiment history](docs/compiler-experiment-history.md). Compare the
  same entry before and after. Include source hashes and commands, preserve
  diagnostic order and keep the 80,000,000 instruction limit unchanged.
- **Native runtime work** starts with [the C backend](docs/native-c-backend.md)
  and the corresponding test or smoke script under `scripts/`.

Check [open issues](https://github.com/barrettbreshears/ObjectiveOxide/issues)
and existing pull requests first. Comment on the issue with your approach to
avoid duplicating work. For a larger change, agree on one testable outcome
before writing code. Please follow the [code of conduct](CODE_OF_CONDUCT.md)
and [report vulnerabilities privately](SECURITY.md).

## Build from a fork

Use macOS or Linux with Git, stable Rust (2024 edition), Cargo and a C toolchain.
On macOS, the Xcode command line tools provide the compiler. On Ubuntu, install
`build-essential`, `pkg-config`, `libssl-dev` and `libsqlite3-dev`. The core checks need no model
weights, API keys, external services or installation of Objective Oxide.

[Fork the repository](https://github.com/barrettbreshears/ObjectiveOxide/fork).
Replace `YOUR_USERNAME` and choose a short branch name for your change.

```sh
git clone https://github.com/YOUR_USERNAME/ObjectiveOxide.git
cd ObjectiveOxide
git remote add upstream https://github.com/barrettbreshears/ObjectiveOxide.git
git switch -c docs/result-example
cargo build --locked --release --manifest-path bootstrap/engine/Cargo.toml
./bin/oox run examples/hello.oox
```

Expect `Hello from Objective Oxide`. Run commands from the repository root.
Rebuild after editing Rust. The launcher prefers a release build even when a
newer debug build exists. If you previously configured a native image, use a
fresh shell without `OOX_NATIVE_*` overrides for these bootstrap checks.

## Test your change

After running Hello World, finish the **Core language** checks before requesting review.

```sh
./bin/oox typecheck
./bin/oox harness harnesses/core.ooxh
```

For a small example, run `./bin/oox run examples/results.oox`. Compare the
two output lines with the `check vm` block in `harnesses/core.ooxh`. When
changing behavior, add a focused [harness](docs/harnesses.md) or regression
test, including a failing input where appropriate. Register new package
harnesses in [oox.pkg](oox.pkg). Update user-facing docs with behavior changes.

| Change | Additional checks |
| --- | --- |
| Language or runtime | `./bin/oox test` runs the package harnesses and source bootstrap. Allow time for native and VM tests. |
| Rust bootstrap | `RUST_MIN_STACK=16777216 RUST_TEST_THREADS=2 cargo test --locked --release --manifest-path bootstrap/engine/Cargo.toml` (append a test name to focus it). |
| Native tooling | Use Node.js 22 and the matching test, e.g. `node --test scripts/native-entry-cost-profile.test.mjs`. |

The **Server platforms** workflow runs the optimized bootstrap with two test
threads so compiler workloads have CPU time for C builds and sanitizer checks.

After the Cargo build, you can run `./bin/oox test` directly in a fresh clone.
It prepares a test compiler from `compiler/ooxc.oox` for the child VM and lexer
checks. You can also run those four checks on their own.

```sh
./bin/oox harness harnesses/runtime-compiler-child.ooxh harnesses/runtime-compiler-lexer.ooxh
```

The focused command uses the compiler from `./bin/oox build` if present.
Otherwise it prepares the test compiler. Use `./bin/oox test` to check source
changes without replacing a previous build.

The [native application audit](docs/native-applications.md#reproduce) checks
every package entry against the same compiler build as the admission sweep.
Run both when changing compiler policy, native lowering or provider access.

**Known baseline issues** include existing `./bin/oox fmt --check` differences.
Compare failures with the same command on the base commit and report any
difference. Avoid reformatting unrelated files.
`./bin/oox doctor` and `release` require [local ONNX assets](docs/onnx-image-backend.md)
that a clean clone lacks. The broader [Server platforms workflow](.github/workflows/server-platforms.yml)
collects native evidence before these release checks. A core pass alone cannot
establish production readiness.

## Open a pull request

1. Review `git diff` and `git status`. Keep generated files, local credentials,
   model weights, uploads and machine-specific paths out of commits.
2. Stage your files by name, commit and run `git push -u origin HEAD`.
3. Open a pull request from your fork into `barrettbreshears/ObjectiveOxide:main`.
   Link the issue, explain the observable change and list checks run, skipped
   or failing. Use a draft for work in progress.
4. To catch up, run `git fetch upstream` and `git merge upstream/main` on your
   topic branch. Push the update and resolve review comments. Maintainers
   squash the PR into `main`, so give it a clear title.

## How main is protected

Every change goes through a pull request. GitHub requires an up-to-date
branch, a passing **Core language** check and resolved conversations. One
approval is required and new commits dismiss stale approvals. While there
is only one maintainer, admins can bypass the approval rule through a PR
for their own changes. The other requirements still apply to admins.
Force pushes and deletion of `main` are blocked.

The [ruleset files](.github/rulesets/) record the GitHub configuration.
Changing a file alone does not change enforcement on GitHub.
