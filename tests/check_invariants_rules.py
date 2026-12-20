#!/usr/bin/env python3
"""Contracts for rules in scripts/check_invariants.py, run against throwaway fixture crates."""
import importlib.util
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("check_invariants", ROOT / "scripts/check_invariants.py")
invariants = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = invariants  # dataclasses resolve annotations through sys.modules
spec.loader.exec_module(invariants)

FIXTURE_PACKAGE = '[package]\nname = "r13-fixture"\nversion = "0.0.0"\nedition = "2021"\n\n'


class EframeLinuxWindowFeaturesTests(unittest.TestCase):
    """R13 must judge the `eframe` declaration the way Cargo reads it, whatever the TOML spelling."""

    def r13(self, dependencies: str) -> list:
        with tempfile.TemporaryDirectory() as tmp:
            crate = Path(tmp)
            (crate / "src").mkdir()
            (crate / "src/lib.rs").write_text("")
            (crate / "Cargo.toml").write_text(FIXTURE_PACKAGE + dependencies)
            return invariants.check_r13_eframe_linux_window_features(crate / "Cargo.toml")

    def assert_missing(self, violations: list, features: str) -> None:
        self.assertEqual(len(violations), 1, violations)
        self.assertEqual(violations[0].rule, "R13:eframe-linux-window-features")
        self.assertIn(f"(missing {features})", violations[0].location)
        self.assertIn("FIX ROOT CAUSE", violations[0].fix_hint)

    def test_repository_manifest_passes(self):
        self.assertEqual(invariants.check_r13_eframe_linux_window_features(), [])

    def test_quoted_default_features_key_is_read(self):
        violations = self.r13(
            '[dependencies]\neframe = { version = "0.29", "default-features" = false, '
            'features = ["default_fonts", "glow", "x11"] }\n'
        )
        self.assert_missing(violations, "wayland")

    def test_single_quoted_feature_names_are_read(self):
        self.assertEqual(
            self.r13(
                "[dependencies]\neframe = { version = '0.29', default-features = false, "
                "features = ['default_fonts', 'glow', 'wayland', 'x11'] }\n"
            ),
            [],
        )

    def test_single_quoted_list_missing_a_feature_fails(self):
        violations = self.r13(
            "[dependencies]\neframe = { version = '0.29', default-features = false, "
            "features = ['default_fonts', 'glow', 'wayland'] }\n"
        )
        self.assert_missing(violations, "x11")

    def test_inline_table_missing_both_features_fails(self):
        violations = self.r13(
            '[dependencies]\neframe = { version = "0.29", default-features = false, features = ["default_fonts", "glow"] }\n'
        )
        self.assert_missing(violations, "wayland, x11")

    def test_dependency_table_form_is_read(self):
        violations = self.r13(
            '[dependencies.eframe]\nversion = "0.29"\ndefault-features = false\nfeatures = ["glow", "x11"]\n'
        )
        self.assert_missing(violations, "wayland")

    def test_default_features_keep_linux_window_features(self):
        self.assertEqual(self.r13('[dependencies]\neframe = { version = "0.29", features = ["glow"] }\n'), [])

    def test_missing_eframe_dependency_fails(self):
        violations = self.r13('[dependencies]\nlog = "0.4"\n')
        self.assertEqual(len(violations), 1, violations)
        self.assertIn("no `eframe` dependency found", violations[0].snippet)


if __name__ == "__main__":
    unittest.main()
