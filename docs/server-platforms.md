# Server Platforms

Created by Barrett Breshears.

Objective Oxide server applications target 64-bit Linux and macOS hosts. An
application package, its `oox.pkg` profile, and its Objective Oxide source are
portable between those operating systems. Deployments must rebuild the runtime
executable for the operating system and CPU architecture where it will run.

## Supported Targets

| Operating system | Architectures | Server use |
| --- | --- | --- |
| Linux | x86_64, arm64 | Primary production target |
| macOS | arm64, x86_64 | Development, staging, and server target |

Do not copy a macOS executable to Linux or a Linux executable to macOS. The
application source and package profile are portable; the executable is native
to its target platform.

## Current Bootstrap

Until the self-hosted Objective Oxide executable replaces the bootstrap, build
the bootstrap runtime on the target platform before using `./bin/oox build`,
`./bin/oox serve`, or `./bin/oox release`:

```sh
cd bootstrap/engine
cargo build --locked --release
```

Then set the launcher to the target-built release executable. The repository
matrix builds and tests the bootstrap runtime, then runs formatter validation,
doctor, package typecheck, harnesses, build, and package release on each
supported target. A green macOS run does not prove Linux compatibility, and
vice versa. `release-audit` remains a staging certification step because it
requires a fresh load-test report from the deployment origin.

`./bin/oox` automatically selects the target-native release executable when it
exists. It falls back to a debug executable only for local development.

## Deployment Requirements

- Use a supported 64-bit Linux or macOS host.
- Pin the runtime version and package source digest.
- Keep platform-native executables separate in release storage.
- Use the same `oox.pkg` production profile only when its environment-backed
  secret names and service endpoints are valid on that host.
- Capture Linux and macOS verification evidence before declaring a release
  portable or production-ready.

This is a supported-target contract, not production approval. The staging
evidence requirements in `production-readiness.md` still apply.
