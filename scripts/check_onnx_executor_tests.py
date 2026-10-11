#!/usr/bin/env python3
import sys
import unittest
from pathlib import Path


def run_tests(suite, stream=sys.stderr):
    result = unittest.TextTestRunner(stream=stream, verbosity=2).run(suite)
    if result.skipped:
        print("ONNX executor gate refuses skipped tests; install the test requirements", file=stream)
    if result.testsRun == 0:
        print("ONNX executor gate refuses an empty suite", file=stream)
    return 0 if result.wasSuccessful() and not result.skipped and result.testsRun > 0 else 1


def main():
    directory = Path(__file__).resolve().parent
    suite = unittest.defaultTestLoader.discover(str(directory), pattern="test_oox_onnx_image.py")
    return run_tests(suite)


if __name__ == "__main__":
    raise SystemExit(main())
