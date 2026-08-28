# SDXL ONNX Model Slot

Created by Barrett Breshears.

This folder is the local slot for:

```text
diffusion://onnx/models/sdxl
```

Put the ONNX diffusion files here when they are available:

```text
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

The Objective Oxide app resolves this folder through its local executor. It
does not call a separate image generation server.
