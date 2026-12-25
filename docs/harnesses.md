# Harnesses

Created by Barrett Breshears.

Harnesses are project-level checks for Objective Oxide apps. They are meant to
cover smoke tests, model dependency checks, API route checks, and eventually AI
evals.

Harness files use `.ooxh`.

## Format

```text
name "local-vision"
set active_model "vision"
set vision_model "ollama://llava:13b"
set model.vision "ollama://llava:13b"
set model.fast "ollama://llama3.2:latest"
set model.image "diffusion://onnx/models/sdxl"

check parse ../examples/hello.oox

check run ../examples/hello.oox
expect-output "Hello from Objective Oxide"
```

Supported checks today:

- `name "<profile-name>"`: gives the harness a runtime profile name.
- `set <key> "<value>"`: makes a config value available to Objective Oxide code
  through `Config.get("<key>")`.
- `check parse <path>`: parses an Objective Oxide source file.
- `check run <path>` runs `main` in the source interpreter.
- `check vm <path>` first compiles the file and checks that the bytecode
  declares a `main` entry. The harness then runs the source interpreter to
  capture output. Use `check bootstrap-vm <path>` to execute the bytecode
  produced by the self-hosted compiler.
- `check typecheck <path> [<path> ...]` checks the listed files together
  without executing them. Include both sides of a cross-file reference.
- `expect-output "<text>"` matches one output line exactly. Put expectations
  immediately after the executable check, in print order. Extra, missing
  or reordered lines fail the check.
- `expect-output-prefix "<text>"`: asserts that the corresponding output line
  starts with the given text. It keeps the output line count and order strict,
  while allowing an explicitly variable suffix such as a generated symbol
  count.

## Try a VM check and a cross-file typecheck

Save this excerpt from [the core harness](../harnesses/core.ooxh) as
`harnesses/quick-start.ooxh`. Source paths are relative to the harness file.

```text
check vm ../examples/results.oox
expect-output "catalog-title"
expect-output "missing"

check typecheck ../examples/cross-file-shared.oox ../examples/cross-file-main.oox
```

From the repository root, run

```sh
./bin/oox harness harnesses/quick-start.ooxh
```

Expect `harness suite complete: 2 passed, 0 failed`. The first check matches
the loaded title and the missing-title case. The second resolves
`SharedButton` and `makeTitle` from the shared file. It produces no program
output, so it takes no `expect-output` lines.

## Run

```sh
./bin/oox harness harnesses/core.ooxh
```

Run multiple harnesses as one suite:

```sh
./bin/oox harness harnesses/core.ooxh harnesses/local-vision.ooxh harnesses/fast-text.ooxh
```

Launch an app with a specific active harness profile:

```sh
./bin/oox run examples/local-llm.oox --harness harnesses/local-vision.ooxh
```

Swap profiles at runtime by restarting the app with a different harness:

```sh
./bin/oox run examples/local-llm.oox --harness harnesses/fast-text.ooxh
```

Objective Oxide code can read the selected profile:

```objective-oxide
let model = Model.require(Config.get("vision_model"));
let profile = Harness.name();
```

Objective Oxide code can also switch profiles while the program is running:

```objective-oxide
Harness.activate("harnesses/local-vision.ooxh");
Config.set("vision_model", "ollama://llava:13b");
```

Models are also profile-driven. Any `model.<name>` setting becomes available to
Objective Oxide code:

```objective-oxide
let names = Model.available();
let current = Model.active();
let dependency = Model.dependency("vision");
Model.use("fast");
let images = ImageModel.available();
```

## Direction

Harnesses should grow into the AI-first testing layer:

- Model dependency resolution checks.
- HTTP route smoke checks.
- Streaming response checks.
- Prompt regression evals.
- Tool-call contract checks.
- Structured output validation.
- Multimodal test fixtures.
