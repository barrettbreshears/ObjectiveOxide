# Package System

Created by Barrett Breshears.

Objective Oxide projects use `oox.pkg` to declare the app, source files,
harnesses, and model dependencies.

## Commands

Create a new app directory with a package file, source file, harness, and
README:

```sh
./bin/oox new my-app
```

Build every source listed in `oox.pkg`. A build runs the complete package
typecheck first, including linked core validation:

```sh
./bin/oox build
```

Run every declared project harness. Add focused regression harnesses to
`oox.pkg` so they are part of the package gate, rather than requiring manual
execution:

```sh
./bin/oox test
```

Type-check every package source:

```sh
./bin/oox typecheck
```

The package typecheck also validates core package symbols across library and
compiler sources so duplicate names are caught before release. It checks those
core sources as one linked graph while excluding their independent `main` entry
points. Examples remain independently runnable unless placed in a
`typecheck_set`.

Type-check linked sources together:

```sh
./bin/oox typecheck-set examples/cross-file-shared.oox examples/cross-file-main.oox
```

Validate package sources, harnesses, main app, and local model paths:

```sh
./bin/oox doctor
```

Generate a project documentation index:

```sh
./bin/oox docs
```

Generate the package symbol index used by compiler and editor tooling:

```sh
./bin/oox symbols
```

Generate editor metadata for Objective Oxide tooling:

```sh
./bin/oox lsp-info
```

Run the editor protocol loop:

```sh
./bin/oox lsp --stdio
```

Format package source, manifest, and harness files:

```sh
./bin/oox fmt
./bin/oox fmt --check
```

Run formatter check, doctor, typecheck, build, test, and write a release
manifest. This validates package artifacts locally, but does not claim staging
load evidence:

```sh
./bin/oox release
```

Create a local install image with a command launcher and runtime boundary file:

```sh
./bin/oox install
```

Run package load tests against the served app:

```sh
./bin/oox load-test
```

Package source declarations must be unique and use the `.oox` extension. The
manifest parser rejects duplicates rather than silently collapsing them, so
source roles and release artifacts always describe one unambiguous graph.
Harness declarations must use `.ooxh`, and profile and model names must be
unique so the active runtime configuration cannot be selected ambiguously.
When present, `main` must be a declared `.oox` package source.
Within one package or profile scope, setting and secret keys must be unique and
cannot overlap. A selected profile may still intentionally override a package
setting or secret of the same name.

Use `asset` to declare a deployable static file used by `Response.file`:

```text
asset "media/site.css"
```

Assets must be unique relative files under `media/` without parent-directory
segments. They are included in the package digest and installed bundle; install
and release audit verify that every declared asset is present.

Run the package security audit:

```sh
./bin/oox security-audit
```

After running `load-test` against the intended staging origin, audit the release
artifacts and report references. This is the certification step and rejects
stale or missing load evidence:

```sh
./bin/oox release-audit
```

Start the app declared by `main` with the `serve_harness` profile:

```sh
./bin/oox serve
```

Compile one source file:

```sh
./bin/oox compile examples/hello.oox
```

Emit bytecode for one source file:

```sh
./bin/oox bytecode examples/hello.oox
```

For a source with imports, `bytecode`, `run`, and `vm` all resolve the same
import graph before producing or executing the entry-point program.

Run one source file through the bytecode VM path:

```sh
./bin/oox vm examples/hello.oox
```

## Manifest Shape

```text
name "objective-oxide"
version "0.1.0"

main "examples/local-llm.oox"
harness "harnesses/core.ooxh"
serve_harness "harnesses/local-vision.ooxh"
active_profile "local"

profile "local"
set server.max_request_bytes "16777216"
set server.read_timeout_ms "15000"
set server.write_timeout_ms "60000"
set media.max_bytes "12582912"
set model.fetch_on_startup "embed"
set jobs.max_active "2"
set jobs.recover_on_startup "true"
secret model.endpoint "OOX_MODEL_ENDPOINT"

library "stdlib/core.oox"
library "stdlib/json.oox"
library "stdlib/streams.oox"
library "stdlib/jobs.oox"
library "stdlib/cluster.oox"
library "stdlib/security.oox"
library "stdlib/devtools.oox"
compiler "compiler/ooxc.oox"
example "examples/hello.oox"

typecheck_set "examples/cross-file-shared.oox" "examples/cross-file-main.oox"

model "vision" "ollama://llava:13b"
model "image" "diffusion://onnx/models/sdxl"
model "embed" "embedding://ollama/nomic-embed-text"
```

## Source Roles And Link Boundaries

`library` declares reusable package code. `compiler` declares language tooling.
`application` declares a runnable application entry source. `example` declares
an independently runnable sample. The older `source` directive remains
supported and receives an inferred role, but new package files should declare a
role explicitly.

`typecheck_set` is an explicit link boundary. Files inside a set are type-checked
together and can resolve declarations from one another. A package build always
checks the complete library and compiler core together; examples and
applications are independent unless they are included in a `typecheck_set`.

Source files can state a direct dependency with an import declaration:

```text
import "cross-file-shared.oox";
```

Import paths are relative to the importing file. They must resolve to a file
declared in the current package or linked typecheck set. Import cycles and paths
outside that boundary are rejected.

## Profiles And Secrets

`profile` starts a named configuration profile. `active_profile` selects which
profile is loaded by package commands that run the app. `set` writes a plain
configuration value. `secret` maps a config key to an environment variable name;
if the variable is present, its value is loaded into runtime settings.

Current server settings:

- `server.max_request_bytes`: maximum HTTP request size.
- `server.read_timeout_ms`: maximum time allowed to receive one HTTP request.
- `server.write_timeout_ms`: maximum time allowed for a client to receive a response.
- `media.max_bytes`: maximum decoded media upload size.
- `model.endpoint`: local model endpoint for `ollama://` dependencies.
- `model.<name>.digest`: optional SHA-256 pin for an `ollama://` or
  `embedding://ollama/` dependency. Startup hydration and model use reject a
  locally installed model whose digest does not match.

For an active `production` profile, every declared `ollama://` and
`embedding://ollama/` model must provide a valid `model.<name>.digest` pin for
the security audit to pass.
- `model.fetch_on_startup`: comma-separated model names, `all`, `true`, or
  `false`. Selected models are checked and fetched before app startup.
- `jobs.max_active`: maximum pending or running worker jobs.
- `jobs.recover_on_startup`: when `true`, interrupted `running` jobs are marked
  failed before app startup.
- `jobs.stream_timeout_ms`: maximum job event stream window.
- `jobs.stream_heartbeat_ms`: heartbeat interval for open job event streams.
- `jobs.image_timeout_ms`: maximum runtime for one ONNX image-generation
  worker before it is stopped and marked failed.
- `jobs.retention_ms`: age after which terminal job registry files are removed.
- `jobs.progress_retention_ms`: age after which orphan progress files are
  removed.
- `jobs.list_limit`: default maximum jobs returned by `GET /jobs`.
- `jobs.list_max_limit`: maximum accepted `limit` for job list requests.
- `load.target`: HTTP origin used by `./bin/oox load-test`.
- `load.paths`: comma-separated request paths used by `./bin/oox load-test`.
- `load.requests`: number of requests per path for `./bin/oox load-test`.
- `database.primary`: application database locator, typically loaded with a
  `secret` directive such as `secret database.primary "OOX_DATABASE_URL"`.

Model dependency schemes currently supported by the package runtime:

- `ollama://model-name`: local text and vision model.
- `diffusion://onnx/model-path`: app-owned local ONNX diffusion image model.
- `embedding://ollama/model-name`: local embedding model.

Database locators supported by the runtime:

- `sqlite://path/to/app.sqlite`: local SQLite database.
- `postgres://...` or `postgresql://...`: PostgreSQL database connection.

Use `Database.open(locator)` with parameterized `execute:parameters:` and
`query:parameters:` calls. See `docs/databases.md` for examples.

Image generation can also be run as a job:

```text
let job = [model generateJob: "a happy puppy" delegate: logger];
```

The delegate receives `imageJobStarted:`, `imageJobProgress:stage:`, and
`imageJobFinished:status:` messages.

Local app tools can be registered and invoked from Objective Oxide:

```text
let tool = Tool.register("uppercase", uppercase);
println([tool invoke: "objective oxide"]);
```

Remote tools use the same invocation protocol and require an explicit
`network.allowed_hosts` entry for their exact `host:port` address:

```text
let tool = Tool.registerRemote("catalog", "catalog.internal:8080", "/tool");
println([tool invoke: "find a red jacket"]);
```

Services can advertise peers for multi-server apps:

```text
let peer = Service.advertise("vision", "127.0.0.1:3000");
println(Service.registry());
println(Service.check("vision"));
let worker = Service.route("first-healthy");
println([peer health]);
println([worker send: "/sync" body: "{}" retries: 2]);
```

Peer records persist across app restarts and include `name`, `address`,
`createdAt`, `updatedAt`, cached health fields, and routing metadata. Served
apps also expose `GET /peers`.

Distributed job delegates can observe peer routing:

```text
[peer routeJob: "image-generation" body: "{}" retries: 2 delegate: logger];
```

Docs and release manifests record secret references by environment variable
name, not by secret value.

`build` writes first-stage IR files to:

```text
build/oox-ir/
```

It also writes bytecode artifacts to:

```text
build/bytecode/
```

Package symbol indexes are written to:

```text
build/symbols/<name>-<version>.symbols.json
```

`install` writes a local install image to:

```text
build/install/<name>-<version>/
```

Each install image includes a manifest at:

```text
build/install/<name>-<version>/manifest.txt
```

Runtime boundary metadata is written to:

```text
build/runtime-boundary/<name>-<version>.boundary
```

`security-audit` writes a release security report to:

```text
build/security/<name>-<version>.security
```

This makes Objective Oxide behave like a project, not just a set of individual
example files.
