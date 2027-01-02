"""Offline regression checks. Run from the public project root."""
import importlib.util
from pathlib import Path
import tempfile
import unittest
import zipfile

spec = importlib.util.spec_from_file_location("budget", Path(__file__).with_name("check_performance.py"))
budget = importlib.util.module_from_spec(spec)
spec.loader.exec_module(budget)


class BudgetTests(unittest.TestCase):
    def test_absolute_limits_inclusive_and_independent(self):
        self.assertFalse(budget.violations(budget.LIMITS, {}, None))
        for name, limit in budget.LIMITS.items():
            metrics = {**budget.LIMITS, name: limit + 1}
            self.assertEqual(len(budget.violations(metrics, {}, None)), 1, name)

    def test_total_and_per_file_growth(self):
        old = {"assets/a.png": 600000}
        self.assertFalse(budget.violations(budget.LIMITS, {"assets/a.webp": 310000}, old))
        self.assertTrue(budget.violations(budget.LIMITS, {"assets/b.webp": 310000}, old))
        self.assertTrue(budget.violations(budget.LIMITS, {**old, "assets/a.webp": 310000}, old))
        self.assertTrue(budget.violations(budget.LIMITS, {**old, "x": 70000, "y": 70000}, old))

    def test_compression_matches_distribution(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            f = folder / "fixture"
            f.write_bytes(bytes(range(256)) * 1500)
            with zipfile.ZipFile(folder / "archive.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=8) as z:
                z.write(f, "fixture")
                self.assertEqual(z.getinfo("fixture").compress_size, budget.deflated(f))

    def test_pack_inventory_matches_public_builder(self):
        root = Path(__file__).resolve().parents[1]
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            exe, wasm = folder / "exe", folder / "wasm"
            exe.write_bytes(b"MZ")
            wasm.write_bytes(b"\0asm\x01\0\0\0")
            metrics = budget.measure(root, exe, wasm, budget.asset_sizes(root))
            self.assertGreater(metrics["raid"], 0)
            self.assertEqual(metrics["field"], sum(p.stat().st_size for p in (root / "assets/field").iterdir()
                                                    if p.is_file()))
            wasm.write_bytes(b"truncated")
            with self.assertRaises(ValueError):
                budget.measure(root, exe, wasm, {})


if __name__ == "__main__":
    unittest.main()
