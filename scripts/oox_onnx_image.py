#!/usr/bin/env python3
import argparse
import json
import sys
from pathlib import Path


def write_progress(path, progress, stage):
    snapshot = {"progress": progress, "stage": stage}
    print(json.dumps(snapshot, separators=(",", ":")), flush=True)
    if not path:
        return
    target = Path(path)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(snapshot, separators=(",", ":")) + "\n")


def load_pipeline(model_dir):
    try:
        from optimum.onnxruntime import ORTStableDiffusionXLPipeline
    except Exception as exc:
        raise RuntimeError(
            "missing Python packages for ONNX image generation. Install with "
            "`.venv/bin/python -m pip install \"optimum[onnxruntime]\" diffusers transformers pillow numpy`"
        ) from exc

    try:
        return ORTStableDiffusionXLPipeline.from_pretrained(
            model_dir,
            provider="CPUExecutionProvider",
        )
    except Exception as exc:
        raise RuntimeError(f"failed to load ONNX diffusion model at `{model_dir}`: {exc}") from exc


def check(model_dir):
    pipe = load_pipeline(model_dir)
    del pipe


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
    try:
        image = pipe(
            prompt,
            num_inference_steps=steps,
            guidance_scale=1.0,
            height=512,
            width=512,
            callback_on_step_end=on_step_end,
        ).images[0]
    except TypeError:
        image = pipe(
            prompt,
            num_inference_steps=steps,
            guidance_scale=1.0,
            height=512,
            width=512,
        ).images[0]
    write_progress(progress, 96, "saving")
    Path(output).parent.mkdir(parents=True, exist_ok=True)
    image.save(output)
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
