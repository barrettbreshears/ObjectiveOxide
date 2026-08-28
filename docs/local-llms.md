# Local LLM Integration

Created by Barrett Breshears.

Objective Oxide should treat local models as runtime capabilities exposed
through the language, not as generated host-language code.

The first supported provider shape is Ollama over its local HTTP API:

```objective-oxide
fn ask(request: Request) -> Response {
    let prompt = [request form: "prompt"];
    let image = [request form: "image"];
    let model = Model.require(Config.get("vision_model"));

    return [model stream: prompt image: image];
}

fn image(request: Request) -> Response {
    let prompt = [request form: "prompt"];
    let model = ImageModel.native();

    return [model generate: prompt];
}

fn askPage() -> Response {
    return Response.html("<form method=\"POST\" action=\"/ask\"><textarea name=\"prompt\"></textarea><button type=\"submit\">Ask</button></form>");
}

fn main() {
    let app = Api.new();

    [app get: "/ask" use: askPage];
    [app post: "/ask" use: ask];
    [app listen: 3000];
}
```

Run the server:

```sh
./bin/oox run examples/local-llm.oox --harness harnesses/local-vision.ooxh
```

The app reads `server.port` from the active profile and falls back to `3000`.
Use `harnesses/local-preview.ooxh` for an isolated browser preview on port
`3001` when another local server already occupies the default port.

Send a prompt:

```sh
curl -X POST http://127.0.0.1:3000/ask -d "prompt=Write+one+sentence+about+Objective+Oxide."
```

The checked-in `local-vision` profile uses `llava:13b`; change the harness
setting if your local Ollama install uses a different image-capable model.

The browser page at `/ask` is a small SPA. It calls the Objective Oxide backend
with `fetch()` and reads the response stream with `ReadableStream`.

Handlers can read query-string values with `[request query: "key"]` and form
values with `[request form: "key"]`.

Harness profiles can be swapped at launch:

```sh
./bin/oox run examples/local-llm.oox --harness harnesses/fast-text.ooxh
```

They can also be activated while the program is running:

```objective-oxide
Harness.activate("harnesses/local-vision.ooxh");
let active = Harness.name();
```

The active harness can also expose multiple model dependency strings:

```text
set active_model "vision"
set model.vision "ollama://llava:13b"
set model.fast "ollama://llama3.2:latest"
set model.image "diffusion://onnx/models/sdxl"
set model.fetch_on_startup "embed"
```

Objective Oxide can inspect and switch them while the app is running:

```objective-oxide
Model.available();
Model.use("fast");
let model = Model.require(Model.dependency(Model.active()));
let textJob = [model completeJob: "Write one sentence about Objective Oxide."];
Job.json([textJob id]);

ImageModel.available();
let imageModel = ImageModel.require("image");

let embedModel = EmbeddingModel.require("embed");
let embedJob = [embedModel embedJob: "Objective Oxide"];
Job.json([embedJob id]);
```

Apps can hydrate selected dependencies on startup:

```text
set model.fetch_on_startup "embed"
```

Use `all` to hydrate every `model.*` entry, or a comma-separated list such as
`fast,embed` to keep startup scoped.

`Model.require` accepts either a declared model name such as `fast` or a direct
`ollama://` dependency string. Use `Model.active()` when an app allows the
active model to change at runtime.

For reproducible deployments, pin a declared local model to the digest reported
by its local model registry:

```text
set model.fast.digest "<64-character-sha256>"
```

The runtime validates that pin before use and after a dependency fetch.

## Direction

- Add explicit model endpoints instead of only default localhost settings.
- Add tool-call request and response types.
- Add local vector search bindings.
- Add native model backends later, such as llama.cpp or MLX.
