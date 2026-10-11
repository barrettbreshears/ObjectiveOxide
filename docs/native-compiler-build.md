# Native Compiler Build

The raw native compiler entrypoint supports `compiler.mode=build`. It compiles
the granted `compiler.input` source to bytecode, lowers it to C, publishes the C
through `build.source`, invokes the granted `build.compiler` and admits the
resulting executable in `build.work`. It does not invoke a shell or resolve PATH.
This mode is implemented in `oox-native.oox`. The installed launcher uses the
related `compiler.mode=build-bytecode` mode after a separate bytecode stage.
Older compiler images may not implement these modes; there is no host-build fallback.

For a trusted image that contains this entrypoint and an existing private work
directory, use explicit capability grants:

```sh
env -i /absolute/image/bin/oox-native --resource-profile compiler \
  --config compiler.mode build --config compiler.input app.oox \
  --config build.platform darwin --source app.oox /absolute/app.oox \
  --output build.source /absolute/private-work/program.c \
  --execute build.compiler /usr/bin/cc \
  --execute-directory build.work /absolute/private-work
```

Grant imported sources with their logical names as usual. `build.platform` must
be `darwin` or `linux`; it is trusted caller configuration, not host detection.
On macOS the compiler constructs literal `-std=c11 -O2 program.c -o program`
arguments. On Linux it constructs `-std=c11 -O2 -B/usr/bin/ program.c -o program`,
then adds `-lcrypto` only when generated C declares `OOX_LINK_CRYPTO 1`.
The fixed GCC prefix supplies tool/support-file lookup while the child environment
remains empty. Caller-provided prefixes, PATH inheritance and shell fallback are
not supported. This does not authenticate transitive system toolchain files.
Bootstrap image export also resolves the fixed Linux `/usr/bin/strip` alias to
a regular, non-symlink, non-set-id executable directly under `/usr/bin` before
granting it. macOS strip selection is unchanged. Invalid/missing targets reject
without fallback; native process admission still refuses a supplied symlink.
This does not authenticate or lease the selected system executable.
Bootstrap stage builders now share fixed C11/O2 flags plus the Linux system
prefix, with matching native report/evidence and Node image validation. Bootstrap
callers supply trusted `platform` configuration; missing/unsupported build
platforms reject. macOS report flags remain unchanged. Full Linux export and
image/site/soak acceptance are separate gates.
The caller must bind the publication grant to `program.c` in the granted work
directory. The fixed output executable is `program`, admitted under that key.
Existing destinations and private partial compiler output are not transactional
rollback; use a fresh, private work directory for each build.

`compiler.mode=build-bytecode` reads granted IR through `native.input`, lowers it,
then uses the same native publication/compiler/result/admission contract. It
does not parse source or need `compiler.input`. Invalid IR rejects before C
publication or compiler execution. The installed `build`, `run` and `serve`
commands first emit bytecode, then invoke this mode with only generated IR,
retained config/profile options and fixed build grants. Source imports are not
forwarded to the lowering/build stage, nor are application grants. This preserves
separate stage instruction budgets and source-diagnostic formatting. C is now
published to private `program.c`, not emitted as intermediate stdout; raw `lower`
and `compile` retain their output ceilings. No resource ceiling was raised.

The launcher derives `darwin`/`linux` from the host and grants `/usr/bin/cc` on
macOS. On Linux it invokes fixed `/usr/bin/readlink -e /usr/bin/cc` with an empty
environment, requires a simple filename directly under `/usr/bin`, and grants
the resulting non-symlink regular executable. Missing/non-executable targets,
resolver failure, traversal, multiple lines and out-of-directory paths reject;
no caller override, PATH lookup or host-build fallback is added. Other Linux
toolchain layouts fail closed. This does not authenticate system files or lease
the resolved executable against concurrent replacement; native admission remains
responsible for its existing identity/mode checks. It grants the
private work directory, requires the exact build receipt, and never constructs
C-compiler flags or directly invokes it. It retains new-destination publication,
application startup, empty environments, signal forwarding and scratch cleanup.
It refuses caller execution/publication grants on its compiler side. Full native
command startup and package lifecycle ownership remain separate gates.

The compiler process receives the caller's environment; its C-compiler child
receives an empty environment and null stdin, a 170-second deadline and a combined
2 MiB stdout/stderr limit. Outer compiler resource ceilings remain unchanged.
Source errors, publication failure, diagnostics, nonzero exit, signals,
cancellation, timeout, compiler stdout or failed executable admission reject
without success stdout. Success prints exactly `native compiler build complete`
and a newline. It does not execute the resulting application. Admission checks
file kind, mode, size and identity but is not code authentication or a sandbox.
Physical budgets, executable races and parent-crash cleanup remain open.

`node scripts/native-compiler-build-smoke.mjs <trusted-native-image>` compiles the
current entrypoint with separate native bytecode/lowering calls, then tests
optimized and ASan/UBSan executables. Preparation remains within existing
instruction ceilings. The suite covers real build/execution, source/platform
rejection, missing publication/admission authority, compiler failures,
diagnostics/output, signal, missing executable and literal Linux link flags
with and without crypto, exact macOS argv and empty child environment checks.
The current suite has 72 optimized/sanitized cases. On Linux the smoke explicitly
grants the canonical compiler file resolved from `/usr/bin/cc`, since the generic
compiler alias is a symlink and native executable admission rejects symlinks.
A compiler-symlink rejection case verifies that admission is not relaxed.
Raw-builder test preparation is distinct from launcher-path verification.
`native-launcher-compiler-smoke.mjs` separately tests the actual launcher with a
native compiler: run, build, published executable execution and existing-output
refusal preserving bytes/inode. Temporary test images are not verified exports.
Linux argv checks on macOS are not Linux execution
acceptance; CI also runs the suite on Linux.

Declaring dormant Process build code does not require process grants when
emitting bytecode or C. No grants is permitted at startup; incomplete supplied
grant pairs still reject, and actual operations require their logical grants.
The focused suite has 36 optimized/sanitized cases, including native construction
and invocation of the actual bootstrap executor, valid bytecode construction,
exact C emission/publication comparison, malformed/empty IR rejection before
publication, missing publication authority and bytecode-build compiler failure.
Both build modes require the lowered C envelope before publication; backend
diagnostics are never treated as C compiler input. The Process suite additionally
checks dormant startup, ungranted execution and partial grants.

Native image export strips local symbols through a separate granted native
operation and then requires exact bytecode reproduction from the stripped
compiler. This keeps aggregate image payload grants within the existing 8 MiB
ceiling. It does not add strip flags to this build mode's fixed C-compiler argv.
Backend changes require regenerated C seeds and a compatible cold first image;
incompatible previous images remain subject to exact tool-regeneration rejection.

The image-backed bootstrap adapter now uses this mode for its initial process
executor and seed-policy tool. Each gets a fresh private work directory, explicit
source/publication/compiler/directory grants and an exact success acknowledgement.
Published C must equal independently emitted C, accounting for emission's single
extra newline. The adapter rejects missing, symlinked, non-executable, set-id,
empty or oversized executables. Older images without build mode fail explicitly;
there is no host C-build fallback on the image-backed path.

Bootstrap adapters now select compiler grants through `native-system-compiler.mjs`:
Linux resolves the fixed system alias to a regular non-symlink, non-set-id file
directly under `/usr/bin`, while macOS keeps its existing compiler path. The setup
adapter still constructs no C flags; native builders retain responsibility for
argv. A Linux setup-grant regression and twenty selector tests cover this boundary.
Native stage flags/report policy have not migrated in this compiler-path step.

All eleven C builds on that path are now initiated in native `.oox`: two setup
tools, two initial seeds, six loop builds and the regenerated policy tool. Setup
builds remain outside the twenty measured stage rows. The starting image and
system C compiler remain trusted; exact C comparison is not authentication.
Cold first-image construction, Node startup/report transport, shell command
startup/publication and the default Rust-host path remain.
