#!/usr/bin/env bash
set -euo pipefail

repo="${OOX_SDXL_ONNX_REPO:-https://huggingface.co/Cyronius/sdxl-lightning-4step-onnx-web/resolve/main}"
target="${OOX_SDXL_ONNX_TARGET:-models/sdxl}"

download() {
  local path="$1"
  local url="${repo}/${path}"
  local output="${target}/${path}"
  mkdir -p "$(dirname "$output")"
  if [ -s "$output" ]; then
    echo "present ${output}"
    return
  fi
  echo "download ${url}"
  curl -L --fail --continue-at - --output "$output" "$url"
}

download "model_index.json"
download "scheduler/scheduler_config.json"
download "text_encoder/config.json"
download "text_encoder/model.onnx"
download "text_encoder/model.onnx_data"
download "text_encoder_2/config.json"
download "text_encoder_2/model.onnx"
download "text_encoder_2/model.onnx_data"
download "tokenizer/special_tokens_map.json"
download "tokenizer/tokenizer_config.json"
download "tokenizer/vocab.json"
download "tokenizer/merges.txt"
download "tokenizer_2/special_tokens_map.json"
download "tokenizer_2/tokenizer_config.json"
download "tokenizer_2/vocab.json"
download "tokenizer_2/merges.txt"
download "unet/config.json"
download "unet/model.onnx"
download "unet/model.onnx_data"
download "vae_decoder/config.json"
download "vae_decoder/model.onnx"
download "vae_decoder/model.onnx_data"

echo "installed ${target}"
