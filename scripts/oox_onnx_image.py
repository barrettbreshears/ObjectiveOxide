#!/usr/bin/env python3
import argparse
import inspect
import io
import json
import os
import sys
import tempfile
from pathlib import Path

MAX_IMAGE_BYTES = 12 * 1024 * 1024
IMAGE_SIZE = (512, 512)


def write_progress(path, progress, stage):
    snapshot = {"progress": progress, "stage": stage}
    serialized = json.dumps(snapshot, separators=(",", ":"))
    if path:
        target = Path(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(
            mode="w", encoding="utf-8", dir=target.parent,
            prefix=f".{target.name}.", delete=False
        ) as temporary:
            staged = Path(temporary.name)
            try:
                temporary.write(serialized + "\n")
                temporary.close()
                os.replace(staged, target)
            finally:
                staged.unlink(missing_ok=True)
    print(serialized, flush=True)


def load_pipeline(model_dir):
    try:
        from onnxruntime import ExecutionMode, SessionOptions
        from optimum.onnxruntime import ORTStableDiffusionXLPipeline
    except Exception as exc:
        raise RuntimeError(
            "missing Python packages for ONNX image generation. Install with "
            "`.venv/bin/python -m pip install \"optimum[onnxruntime]\" diffusers transformers pillow numpy`"
        ) from exc

    try:
        # Each diffusion component owns a session; avoid a CPU-sized pool per component.
        session_options = SessionOptions()
        session_options.intra_op_num_threads = 1
        session_options.inter_op_num_threads = 1
        session_options.execution_mode = ExecutionMode.ORT_SEQUENTIAL
        return ORTStableDiffusionXLPipeline.from_pretrained(
            model_dir,
            provider="CPUExecutionProvider",
            session_options=session_options,
        )
    except Exception as exc:
        raise RuntimeError(f"failed to load ONNX diffusion model at `{model_dir}`: {exc}") from exc


def check(model_dir):
    pipe = load_pipeline(model_dir)
    del pipe


def validate_staged_image(path):
    from PIL import Image

    with open(path, "rb") as source:
        encoded = source.read(MAX_IMAGE_BYTES + 1)
    if not encoded or len(encoded) > MAX_IMAGE_BYTES:
        raise RuntimeError("ONNX staged image is empty or exceeds 12 MiB")
    with Image.open(io.BytesIO(encoded), formats=["PNG"]) as decoded:
        if decoded.get_format_mimetype() != "image/png" \
                or decoded.size != IMAGE_SIZE or decoded.mode not in ("RGB", "RGBA") \
                or getattr(decoded, "n_frames", 1) != 1:
            raise RuntimeError("ONNX staged image requires a single 512x512 RGB/RGBA PNG")
        decoded.verify()
    # verify checks file integrity without decoding; reopen for full pixel validation.
    with Image.open(io.BytesIO(encoded), formats=["PNG"]) as decoded:
        decoded.load()


def publish_image(image, output):
    target = Path(output)
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(
        dir=target.parent, prefix=f".{target.name}.", suffix=target.suffix, delete=False
    ) as temporary:
        staged = Path(temporary.name)
    try:
        image.save(staged)
        validate_staged_image(staged)
        os.replace(staged, target)
    finally:
        staged.unlink(missing_ok=True)


def generate(model_dir, prompt, output, progress=None):
    write_progress(progress, 10, "loading")
    pipe = load_pipeline(model_dir)
    steps = 4
    write_progress(progress, 20, "loaded")

    def on_step_end(pipeline, step, timestep, callback_kwargs):
        del pipeline, timestep
        write_progress(progress, min(95, 25 + int(((step + 1) / steps) * 70)), "denoising")
        return callback_kwargs

    write_progress(progress, 25, "rendering")
    options = dict(num_inference_steps=steps, guidance_scale=1.0, height=IMAGE_SIZE[1], width=IMAGE_SIZE[0])
    parameters = inspect.signature(pipe.__call__).parameters
    callback = parameters.get("callback_on_step_end")
    if (callback is not None and callback.kind in (
        inspect.Parameter.POSITIONAL_OR_KEYWORD, inspect.Parameter.KEYWORD_ONLY
    )) or any(parameter.kind == inspect.Parameter.VAR_KEYWORD for parameter in parameters.values()):
        options["callback_on_step_end"] = on_step_end
    image = pipe(prompt, **options).images[0]
    write_progress(progress, 96, "saving")
    publish_image(image, output)
    write_progress(progress, 100, "finished")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--progress")
    parser.add_argument("model_dir")
    parser.add_argument("prompt", nargs="?")
    parser.add_argument("output", nargs="?")
    args = parser.parse_args()

    try:
        if args.check:
            check(args.model_dir)
        else:
            if not args.prompt or not args.output:
                raise RuntimeError("prompt and output path are required")
            generate(args.model_dir, args.prompt, args.output, args.progress)
    except Exception as exc:
        print(str(exc), file=sys.stderr)
        return 1

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
