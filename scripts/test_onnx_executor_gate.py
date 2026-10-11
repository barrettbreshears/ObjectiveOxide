import importlib.util
import io
import subprocess
import sys
import unittest
from pathlib import Path

path = Path(__file__).with_name("check_onnx_executor_tests.py")
spec = importlib.util.spec_from_file_location("onnx_executor_gate", path)
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class ExecutorGateTests(unittest.TestCase):
    def run_case(self, callback):
        output = io.StringIO()
        status = gate.run_tests(unittest.TestSuite([unittest.FunctionTestCase(callback)]), output)
        return status, output.getvalue()

    def test_passing_suite_is_accepted(self):
        status, output = self.run_case(lambda: None)
        self.assertEqual(status, 0)
        self.assertIn("OK", output)

    def test_failure_and_error_are_refused(self):
        for exception in [AssertionError("failure"), RuntimeError("error")]:
            def fail():
                raise exception
            with self.subTest(exception=exception):
                status, output = self.run_case(fail)
                self.assertEqual(status, 1)
                self.assertIn("FAILED", output)

    def test_skip_is_refused_even_when_unittest_reports_success(self):
        def skip():
            raise unittest.SkipTest("dependency unavailable")
        status, output = self.run_case(skip)
        self.assertEqual(status, 1)
        self.assertIn("OK (skipped=1)", output)
        self.assertIn("refuses skipped tests", output)

    def test_empty_suite_is_refused(self):
        output = io.StringIO()
        self.assertEqual(gate.run_tests(unittest.TestSuite(), output), 1)
        self.assertIn("refuses an empty suite", output.getvalue())

    def test_real_cli_without_site_packages_refuses_missing_pillow(self):
        result = subprocess.run([sys.executable, "-I", "-S", "-B", str(path)],
            capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn("Pillow required for real PNG fixtures", result.stderr)
        self.assertIn("refuses skipped tests", result.stderr)
        self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
