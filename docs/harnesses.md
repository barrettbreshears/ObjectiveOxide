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
- `check run <path>`: runs an Objective Oxide source file.
- `expect-output "<text>"`: asserts exact captured `println` output for the
  preceding `check run`.
- `expect-output-prefix "<text>"`: asserts that the corresponding output line
  starts with the given text. It keeps the output line count and order strict,
  while allowing an explicitly variable suffix such as a generated symbol
  count.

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
