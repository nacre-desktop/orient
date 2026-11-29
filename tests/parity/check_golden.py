"""Compare installed Python bindings to the frozen, parsed reference values."""

import gzip
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image
from orient import classic, export, extract, template_engine
from make_golden import outcome, unpack

GOLDEN = Path(__file__).with_name("golden")


def frozen_default(data, mode):
    """The default palette the reference templates were rendered with (palettes: Rust faithful tests)."""
    options = {"mode": mode, "variant": "tonalspot", "flavour": "default"}
    return next(r["expected"]["value"] for r in data["defaults"] if r["options"] == options)


class GoldenParity(unittest.TestCase):
    def test_reference(self):
        data = unpack(json.loads(gzip.decompress((GOLDEN / "outputs.json.gz").read_bytes())))
        with tempfile.TemporaryDirectory():
            for case in data["images"]:
                decoded = [Image.open(GOLDEN / name).convert("RGBA") for name in case["frames"]]
                # Use original gallery sources when available, or exact normalized pixels.
                gallery = Path(__file__).parents[1] / "orient-gallery/images"
                source = next(iter(gallery.glob(case["name"] + ".*")), GOLDEN / case["frames"][0])
                with (
                    patch.object(extract, "frames", return_value=decoded),
                    patch.object(classic, "frames", return_value=decoded),
                    patch.object(extract, "normalize", return_value=decoded[0]),
                ):
                    self.assertEqual(
                        outcome(lambda source=source: extract.analyze(source)), case["analysis"], case["name"]
                    )
                    self.assertEqual(
                        outcome(lambda source=source: classic.analyze(source)), case["classic"], case["name"]
                    )
                    for sample in case["samples"]:
                        self.assertEqual(
                            outcome(
                                lambda sample=sample, source=source: extract.sample_color(source, *sample["point"])
                            ),
                            sample["expected"],
                            (case["name"], sample["point"]),
                        )
            api = json.loads((GOLDEN.parent / "golden-api.json").read_text())
            for record in api["templates"]:
                self.assertEqual(
                    outcome(
                        lambda record=record: template_engine.render_values(
                            record["template"], record["values"], custom=record["custom"]
                        )
                    ),
                    record["expected"],
                )
            for record in data["templates"]:
                self.assertEqual(
                    outcome(lambda record=record: export.render(record["text"], frozen_default(data, record["mode"]))),
                    record["expected"],
                )
            for record in data["expressions"]:
                self.assertEqual(
                    outcome(lambda record=record: template_engine.render_values(*record["args"], **record["kwargs"])),
                    record["expected"],
                )


if __name__ == "__main__":
    unittest.main()
