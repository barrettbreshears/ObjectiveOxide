import importlib.util
import contextlib
import io
import json
import sys
import struct
import tempfile
import threading
import types
import unittest
import zlib
from pathlib import Path
from unittest.mock import Mock, patch

try:
    from PIL import Image
except ImportError:
    Image = None


spec = importlib.util.spec_from_file_location(
    "oox_onnx_image", Path(__file__).with_name("oox_onnx_image.py")
)
executor = importlib.util.module_from_spec(spec)
spec.loader.exec_module(executor)


class ProgressPublicationTests(unittest.TestCase):
    def test_snapshot_is_complete_before_matching_stdout_event(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "nested" / "progress.json"
            output = io.StringIO()
            replace = executor.os.replace
            def publish(staged, destination):
                self.assertEqual(staged.parent, target.parent)
                self.assertEqual(output.getvalue(), "")
                self.assertEqual(json.loads(staged.read_text()), {"progress": 42, "stage": "denoising"})
                replace(staged, destination)
            with contextlib.redirect_stdout(output), patch.object(executor.os, "replace", side_effect=publish):
                executor.write_progress(target, 42, "denoising")
            self.assertEqual(output.getvalue(), target.read_text())
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_failed_publication_preserves_snapshot_without_stdout_event(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "progress.json"
            previous = '{"progress":25,"stage":"rendering"}\n'
            target.write_text(previous)
            output = io.StringIO()
            with contextlib.redirect_stdout(output), \
                    patch.object(executor.os, "replace", side_effect=OSError("replace refused")):
                with self.assertRaisesRegex(OSError, "replace refused"):
                    executor.write_progress(target, 100, "finished")
            self.assertEqual(target.read_text(), previous)
            self.assertEqual(output.getvalue(), "")
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_no_path_still_emits_progress(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            executor.write_progress(None, 10, "loading")
        self.assertEqual(json.loads(output.getvalue()), {"progress": 10, "stage": "loading"})

    def test_partial_staging_write_failure_keeps_previous_snapshot(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "progress.json"
            target.write_text('{"progress":25,"stage":"rendering"}\n')
            previous = target.read_text()
            temporary = tempfile.NamedTemporaryFile(mode="w", dir=directory, delete=False)
            write = temporary.write
            def fail(value):
                write(value[:5])
                raise OSError("disk full")
            output = io.StringIO()
            with contextlib.redirect_stdout(output), \
                    patch.object(executor.tempfile, "NamedTemporaryFile", return_value=temporary), \
                    patch.object(temporary, "write", side_effect=fail):
                with self.assertRaisesRegex(OSError, "disk full"):
                    executor.write_progress(target, 100, "finished")
            self.assertEqual(target.read_text(), previous)
            self.assertEqual(output.getvalue(), "")
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_concurrent_readers_only_observe_complete_snapshots(self):
        with tempfile.TemporaryDirectory() as directory, contextlib.redirect_stdout(io.StringIO()):
            target = Path(directory) / "progress.json"
            executor.write_progress(target, 0, "loading")
            stopped = threading.Event()
            errors = []
            observed = []
            def read():
                while not stopped.is_set():
                    try:
                        snapshot = json.loads(target.read_text())
                        if set(snapshot) != {"progress", "stage"}:
                            raise ValueError("partial snapshot")
                        observed.append(snapshot["progress"])
                    except Exception as error:
                        errors.append(error)
            reader = threading.Thread(target=read)
            reader.start()
            try:
                for progress in range(1, 101):
                    executor.write_progress(target, progress, "denoising")
            finally:
                stopped.set()
                reader.join(timeout=2)
            self.assertFalse(reader.is_alive())
            self.assertFalse(errors)
            self.assertTrue(observed)
            self.assertEqual(json.loads(target.read_text())["progress"], 100)
            self.assertEqual(list(target.parent.iterdir()), [target])


class SessionPolicyTests(unittest.TestCase):
    def setUp(self):
        self.pipeline = Mock()
        self.sequential = object()
        self.modules = {
            "onnxruntime": types.SimpleNamespace(
                SessionOptions=types.SimpleNamespace,
                ExecutionMode=types.SimpleNamespace(ORT_SEQUENTIAL=self.sequential),
            ),
            "optimum": types.ModuleType("optimum"),
            "optimum.onnxruntime": types.SimpleNamespace(
                ORTStableDiffusionXLPipeline=self.pipeline
            ),
        }

    def test_cpu_sessions_use_explicit_single_thread_policy(self):
        with patch.dict(sys.modules, self.modules):
            result = executor.load_pipeline("model directory")
        self.assertIs(result, self.pipeline.from_pretrained.return_value)
        args, kwargs = self.pipeline.from_pretrained.call_args
        self.assertEqual(args, ("model directory",))
        self.assertEqual(kwargs["provider"], "CPUExecutionProvider")
        options = kwargs["session_options"]
        self.assertEqual(options.intra_op_num_threads, 1)
        self.assertEqual(options.inter_op_num_threads, 1)
        self.assertIs(options.execution_mode, self.sequential)

    def test_loads_do_not_share_mutable_session_options(self):
        with patch.dict(sys.modules, self.modules):
            executor.check("models/first")
            executor.load_pipeline("models/second")
        calls = self.pipeline.from_pretrained.call_args_list
        self.assertIsNot(calls[0].kwargs["session_options"], calls[1].kwargs["session_options"])

    def test_load_failure_is_not_retried_or_hidden(self):
        failure = ValueError("invalid model")
        self.pipeline.from_pretrained.side_effect = failure
        with patch.dict(sys.modules, self.modules):
            with self.assertRaisesRegex(RuntimeError, "failed to load ONNX diffusion model") as raised:
                executor.load_pipeline("models/broken")
        self.assertIs(raised.exception.__cause__, failure)
        self.pipeline.from_pretrained.assert_called_once()

    def test_missing_runtime_remains_an_actionable_failure(self):
        with patch.dict(sys.modules, {"onnxruntime": None}):
            with self.assertRaisesRegex(RuntimeError, "missing Python packages") as raised:
                executor.load_pipeline("models/missing")
        self.assertIsInstance(raised.exception.__cause__, ImportError)


class GenerationTests(unittest.TestCase):
    def run_generation(self, pipeline):
        with patch.object(executor, "load_pipeline", return_value=pipeline), \
                patch.object(executor, "write_progress") as progress, \
                patch.object(executor, "publish_image") as publish:
            executor.generate("models/local", "test prompt", "image.png", "progress.json")
        publish.assert_called_once()
        self.assertEqual(publish.call_args.args[1], "image.png")
        return progress

    def test_modern_callback_preserves_state_and_reports_completion(self):
        image = Mock()
        calls = []

        class Pipeline:
            def __call__(self, prompt, *, callback_on_step_end, **options):
                calls.append((prompt, options))
                state = {"latents": object()}
                self_test.assertIs(callback_on_step_end(self, 3, 0, state), state)
                return types.SimpleNamespace(images=[image])

        self_test = self
        progress = self.run_generation(Pipeline())
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0][0], "test prompt")
        self.assertEqual(calls[0][1], dict(num_inference_steps=4, guidance_scale=1.0, height=512, width=512))
        progress.assert_any_call("progress.json", 95, "denoising")
        progress.assert_called_with("progress.json", 100, "finished")

    def test_legacy_signature_renders_once_without_callback(self):
        image = Mock()
        calls = []

        class Pipeline:
            def __call__(self, prompt, *, num_inference_steps, guidance_scale, height, width):
                calls.append(prompt)
                return types.SimpleNamespace(images=[image])

        progress = self.run_generation(Pipeline())
        self.assertEqual(calls, ["test prompt"])
        self.assertNotIn("denoising", [call.args[2] for call in progress.call_args_list])

    def test_internal_type_error_is_not_retried_or_reported_finished(self):
        failure = TypeError("invalid inference tensor")
        pipeline = Mock(side_effect=failure)
        with patch.object(executor, "load_pipeline", return_value=pipeline), \
                patch.object(executor, "write_progress") as progress:
            with self.assertRaises(TypeError) as raised:
                executor.generate("models/local", "prompt", "image.png")
        self.assertIs(raised.exception, failure)
        pipeline.assert_called_once()
        self.assertNotIn("finished", [call.args[2] for call in progress.call_args_list])

    def test_save_failure_does_not_report_completion(self):
        image = Mock()
        pipeline = Mock(return_value=types.SimpleNamespace(images=[image]))
        with patch.object(executor, "load_pipeline", return_value=pipeline), \
                patch.object(executor, "write_progress") as progress, \
                patch.object(executor, "publish_image", side_effect=OSError("disk full")) as publish:
            with self.assertRaisesRegex(OSError, "disk full"):
                executor.generate("models/local", "prompt", "image.png")
        pipeline.assert_called_once()
        publish.assert_called_once_with(image, "image.png")
        self.assertNotIn("finished", [call.args[2] for call in progress.call_args_list])


class ImagePublicationTests(unittest.TestCase):
    def test_success_replaces_existing_output_after_complete_save(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "image.png"
            target.write_bytes(b"previous image")
            def save(staged):
                self.assertEqual(target.read_bytes(), b"previous image")
                self.assertEqual(staged.parent, target.parent)
                self.assertEqual(staged.suffix, ".png")
                staged.write_bytes(b"complete image")
            with patch.object(executor, "validate_staged_image") as validate:
                executor.publish_image(types.SimpleNamespace(save=save), target)
            validate.assert_called_once()
            self.assertEqual(target.read_bytes(), b"complete image")
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_partial_save_failure_preserves_existing_output_and_cleans_stage(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "image.png"
            target.write_bytes(b"previous image")
            def save(staged):
                staged.write_bytes(b"partial")
                raise OSError("disk full")
            with self.assertRaisesRegex(OSError, "disk full"):
                executor.publish_image(types.SimpleNamespace(save=save), target)
            self.assertEqual(target.read_bytes(), b"previous image")
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_replace_failure_preserves_output_and_cleans_stage(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "image.png"
            target.write_bytes(b"previous image")
            image = types.SimpleNamespace(save=lambda staged: staged.write_bytes(b"complete"))
            with patch.object(executor, "validate_staged_image"), \
                    patch.object(executor.os, "replace", side_effect=OSError("replace refused")):
                with self.assertRaisesRegex(OSError, "replace refused"):
                    executor.publish_image(image, target)
            self.assertEqual(target.read_bytes(), b"previous image")
            self.assertEqual(list(target.parent.iterdir()), [target])

    def test_failed_first_save_does_not_publish_partial_output(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "nested" / "image.png"
            def save(staged):
                staged.write_bytes(b"partial")
                raise OSError("save refused")
            with self.assertRaisesRegex(OSError, "save refused"):
                executor.publish_image(types.SimpleNamespace(save=save), target)
            self.assertFalse(target.exists())
            self.assertEqual(list(target.parent.iterdir()), [])


@unittest.skipIf(Image is None, "Pillow required for real PNG fixtures")
class ImageValidationTests(unittest.TestCase):
    def png(self, mode="RGB", size=(512, 512)):
        encoded = io.BytesIO()
        Image.new(mode, size).save(encoded, format="PNG")
        return encoded.getvalue()

    def validate(self, encoded):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "image.png"
            path.write_bytes(encoded)
            executor.validate_staged_image(path)

    def single_frame_apng(self):
        encoded = self.png()
        def chunk(kind, payload):
            return struct.pack(">I", len(payload)) + kind + payload \
                + struct.pack(">I", zlib.crc32(kind + payload))
        control = chunk(b"acTL", struct.pack(">II", 1, 0))
        frame = chunk(b"fcTL", struct.pack(">IIIIIHHBB", 0, 512, 512, 0, 0, 1, 10, 0, 0))
        return encoded[:33] + control + frame + encoded[33:]

    def test_single_frame_apng_is_refused_despite_static_frame_count(self):
        encoded = self.single_frame_apng()
        with Image.open(io.BytesIO(encoded)) as image:
            self.assertEqual(image.n_frames, 1)
            self.assertFalse(image.is_animated)
            self.assertEqual(image.get_format_mimetype(), "image/apng")
            image.load()
        with self.assertRaisesRegex(RuntimeError, "single 512x512"):
            self.validate(encoded)

    def test_apng_save_preserves_existing_output_and_removes_stage(self):
        encoded = self.single_frame_apng()
        for previous in [None, self.png()]:
            with self.subTest(existing=previous is not None), tempfile.TemporaryDirectory() as directory:
                target = Path(directory) / "image.png"
                if previous is not None:
                    target.write_bytes(previous)
                image = types.SimpleNamespace(save=lambda staged: staged.write_bytes(encoded))
                with self.assertRaisesRegex(RuntimeError, "single 512x512"):
                    executor.publish_image(image, target)
                if previous is None:
                    self.assertFalse(target.exists())
                    self.assertEqual(list(target.parent.iterdir()), [])
                else:
                    self.assertEqual(target.read_bytes(), previous)
                    self.assertEqual(list(target.parent.iterdir()), [target])

    def test_apng_pipeline_image_never_reports_finished(self):
        encoded = self.single_frame_apng()
        image = types.SimpleNamespace(save=lambda staged: staged.write_bytes(encoded))
        pipeline = Mock(return_value=types.SimpleNamespace(images=[image]))
        with tempfile.TemporaryDirectory() as directory, \
                patch.object(executor, "load_pipeline", return_value=pipeline), \
                patch.object(executor, "write_progress") as progress:
            target = Path(directory) / "image.png"
            with self.assertRaisesRegex(RuntimeError, "single 512x512"):
                executor.generate("model", "prompt", target)
            self.assertFalse(target.exists())
            self.assertEqual(list(target.parent.iterdir()), [])
        pipeline.assert_called_once()
        self.assertNotIn("finished", [call.args[2] for call in progress.call_args_list])

    def test_real_rgb_and_rgba_images_publish_and_decode(self):
        for mode in ["RGB", "RGBA"]:
            with self.subTest(mode=mode), tempfile.TemporaryDirectory() as directory:
                target = Path(directory) / "image.png"
                executor.publish_image(Image.new(mode, (512, 512)), target)
                with Image.open(target) as image:
                    image.load()
                    self.assertEqual(image.size, (512, 512))
                    self.assertEqual(image.mode, mode)
                self.assertEqual(list(target.parent.iterdir()), [target])

    def test_empty_oversized_non_png_and_truncated_files_are_refused(self):
        for encoded in [b"", b"not a PNG", self.png()[:40],
                        self.png() + bytes(executor.MAX_IMAGE_BYTES)]:
            with self.subTest(length=len(encoded)), self.assertRaises(Exception):
                self.validate(encoded)

    def test_wrong_dimensions_modes_and_animation_are_refused(self):
        animated = io.BytesIO()
        Image.new("RGB", (512, 512), "red").save(animated, format="PNG", save_all=True,
            append_images=[Image.new("RGB", (512, 512), "blue")], duration=100)
        for encoded in [self.png(size=(513, 512)), self.png(mode="L"), animated.getvalue()]:
            with self.subTest(length=len(encoded)), self.assertRaisesRegex(RuntimeError, "single 512x512"):
                self.validate(encoded)

    def test_crc_corruption_is_refused(self):
        encoded = bytearray(self.png())
        encoded[29] ^= 1
        with self.assertRaises(Exception):
            self.validate(encoded)

    def test_crc_valid_invalid_compressed_pixels_are_refused(self):
        encoded = bytearray(self.png())
        offset = 8
        while encoded[offset + 4:offset + 8] != b"IDAT":
            offset += 12 + struct.unpack(">I", encoded[offset:offset + 4])[0]
        length = struct.unpack(">I", encoded[offset:offset + 4])[0]
        encoded[offset + 8:offset + 10] = b"\x00\x00"
        crc = zlib.crc32(encoded[offset + 4:offset + 8 + length])
        encoded[offset + 8 + length:offset + 12 + length] = struct.pack(">I", crc)
        with Image.open(io.BytesIO(encoded)) as image:
            image.verify()
        with self.assertRaises(Exception):
            self.validate(encoded)

    def test_invalid_save_preserves_existing_image_and_removes_stage(self):
        for previous in [None, self.png()]:
            with self.subTest(existing=previous is not None), tempfile.TemporaryDirectory() as directory:
                target = Path(directory) / "image.png"
                if previous is not None:
                    target.write_bytes(previous)
                image = types.SimpleNamespace(save=lambda staged: staged.write_bytes(b"invalid"))
                with self.assertRaises(Exception):
                    executor.publish_image(image, target)
                if previous is None:
                    self.assertFalse(target.exists())
                    self.assertEqual(list(target.parent.iterdir()), [])
                else:
                    self.assertEqual(target.read_bytes(), previous)
                    self.assertEqual(list(target.parent.iterdir()), [target])

    def test_invalid_pipeline_image_does_not_report_finished(self):
        image = types.SimpleNamespace(save=lambda staged: staged.write_bytes(b"invalid"))
        pipeline = Mock(return_value=types.SimpleNamespace(images=[image]))
        with tempfile.TemporaryDirectory() as directory, \
                patch.object(executor, "load_pipeline", return_value=pipeline), \
                patch.object(executor, "write_progress") as progress:
            with self.assertRaises(Exception):
                executor.generate("model", "prompt", Path(directory) / "image.png")
        pipeline.assert_called_once()
        self.assertNotIn("finished", [call.args[2] for call in progress.call_args_list])


if __name__ == "__main__":
    unittest.main()
