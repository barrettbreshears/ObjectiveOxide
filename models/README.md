# Objective Oxide Models

Created by Barrett Breshears.

Model weights are intentionally not committed to this repository.

For the ONNX image backend, place an exported diffusion model under:

```text
models/sdxl/
```

The runtime dependency string for that folder is:

```text
diffusion://onnx/models/sdxl
```

Expected shape for the first real executor:

```text
models/sdxl/
  model_index.json
  scheduler/scheduler_config.json
  text_encoder/model.onnx
  text_encoder/model.onnx_data
  text_encoder_2/model.onnx
  text_encoder_2/model.onnx_data
  unet/model.onnx
  unet/model.onnx_data
  vae_decoder/model.onnx
  vae_decoder/model.onnx_data
  tokenizer/vocab.json
  tokenizer/merges.txt
  tokenizer_2/vocab.json
  tokenizer_2/merges.txt
```

Until the ONNX executor is installed, Objective Oxide will return a typed
`501 Not Implemented` response instead of pretending to generate an image.
