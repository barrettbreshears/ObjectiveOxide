# ONNX Image Backend

Created by Barrett Breshears.

Objective Oxide image generation runs through an app-owned local executor. It
does not require a separate HTTP server for Stable Diffusion, SDXL, FLUX, or
similar models.

## Dependency Shape

Harnesses declare image models with `diffusion://onnx/...`:

```text
set model.image "diffusion://onnx/models/sdxl"
```

Objective Oxide code loads that model by name:

```objective-oxide
let model = ImageModel.require("image");
return [model generate: prompt];
```

Long-running image generation can also be queued:

```objective-oxide
let job = [model enqueue: prompt];
let id = [job id];
Job.status(id);
Job.progress(id);
Job.stage(id);
Job.json(id);
```

## Runtime Boundary

The runtime resolves the dependency, validates the local model directory, and
launches the local ONNX executor at `scripts/oox_onnx_image.py`. The browser
only talks to the Objective Oxide app. No separate image server is required.

The current executor uses Optimum plus ONNX Runtime from a local Python
environment. By default it uses the project `.venv`. Set `OOX_ONNX_PYTHON` to
an absolute or project-relative Python executable when the ONNX dependencies
live in a dedicated environment. The executable must be a file; an invalid
override falls back to `.venv` and then `python3`.

For example, a dedicated local environment can be selected for every command:

```sh
OOX_ONNX_PYTHON=.venv-onnx/bin/python ./bin/oox doctor
```

A native executor can later replace this local worker boundary while preserving
the same `ImageModelProvider::Onnx` API.

Queued image jobs consume line-delimited JSON progress snapshots from the
executor's stdout. Each snapshot has `progress` and `stage`, and the app
mirrors it into the durable job registry immediately. The progress file remains
as a compatibility fallback for an older executor. The SPA receives snapshots
through `GET /jobs/<id>/events`.

## Expected Model Layout

```text
models/sdxl/
  model_index.json
  scheduler/scheduler_config.json
  text_encoder/config.json
  text_encoder/model.onnx
  text_encoder/model.onnx_data
  text_encoder_2/config.json
  text_encoder_2/model.onnx
  text_encoder_2/model.onnx_data
  tokenizer/special_tokens_map.json
  tokenizer/tokenizer_config.json
  tokenizer/vocab.json
  tokenizer/merges.txt
  tokenizer_2/special_tokens_map.json
  tokenizer_2/tokenizer_config.json
  tokenizer_2/vocab.json
  tokenizer_2/merges.txt
  unet/config.json
  unet/model.onnx
  unet/model.onnx_data
  vae_decoder/config.json
  vae_decoder/model.onnx
  vae_decoder/model.onnx_data
```

Install the default public SDXL Lightning ONNX bundle:

```sh
bash scripts/install-sdxl-onnx.sh
```

The executor should keep improving in these areas:

- Load tokenizer and scheduler metadata once per model.
- Keep ONNX sessions warm across requests.
- Reuse buffers across denoising steps.
- Keep executor-native progress events stable. Worker jobs persist executor
  loading, rendering, denoising, saving, and finished stages when the backend
  reports them.
- Support CPU first, then Apple Silicon acceleration if the ONNX Runtime build
  supports it.

## Current Behavior

When the model files and local Python packages are present, `/image` writes a
PNG file under `media/generated/` and returns JSON with both a served URL and a
data URL:

```json
{"dataUrl":"data:image/png;base64,...","path":"media/generated/image-123.png","url":"/media/generated/image-123.png","mime":"image/png"}
```

If the backend is not ready, the route returns JSON identifying the missing
piece. Objective Oxide should not fake images or silently call another server.
`./bin/oox doctor` and `./bin/oox release` also verify each configured ONNX
image dependency, its required model files, and pipeline loading through the
local executor. A release cannot pass while a declared image model is
unavailable.

The sample app also exposes:

```text
GET /image-status
POST /image-job
GET /jobs
GET /jobs/<id>
GET /jobs/<id>/events
```

`GET /image-status` calls `ImageModel.status("image")` and reports whether the
configured ONNX model directory and required model files are present. `POST
/image-job` enqueues image generation and returns the job JSON immediately.
`GET /jobs` lists registry entries newest first. `GET /jobs/<id>` returns the
persisted progress state for polling. `GET /jobs/<id>/events` streams
newline-delimited JSON progress snapshots for SPAs and peer servers.
Generated image files are served through the built-in confined `/media/...`
route.
