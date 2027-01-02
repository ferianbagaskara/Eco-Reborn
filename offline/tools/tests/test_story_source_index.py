"""Validate public source tracking structure, never infer runtime story coverage."""
import copy
import csv
from pathlib import Path
import re
import unittest
from urllib.parse import urlsplit


ROOT = Path(__file__).resolve().parents[3]
SCOPES = {"tutorial", "main", "weapon_gate", "bonus_lore"}
HEADINGS = {"context_heading": "con", "objective_heading": "obj",
            "scene_location_heading": "sce", "subscene_variant_heading": "sub"}
KEY = re.compile(r"[A-Za-z0-9_-]+:(con|obj|sce|sub):[0-9]{3,}\Z")
REQUIRED = {"source_index_id", "scope", "chapter", "segment", "route", "heading_type",
            "ordinal_in_type", "parent_source_index_id", "source_url", "mapping_status",
            "required_for_solo", "runtime_status"}


def validate(rows):
    """Return fixed issue labels. Status values remain evolvable with reviewed work."""
    if not rows:
        return {"empty_index"}
    errors, identifiers, urls = set(), {}, set()
    for row in rows:
        if not REQUIRED.issubset(row) or None in row or any(value is None for value in row.values()):
            errors.add("row_shape")
            continue
        ident, kind, url = row["source_index_id"], row["heading_type"], row["source_url"]
        key = KEY.fullmatch(ident)
        if not key or key.group(1) != HEADINGS.get(kind):
            errors.add("tracking_id_format")
        if ident in identifiers:
            errors.add("duplicate_tracking_id")
        identifiers[ident] = row
        if row["scope"] not in SCOPES or kind not in HEADINGS:
            errors.add("unknown_category")
        if not row["ordinal_in_type"].isascii() or not row["ordinal_in_type"].isdigit() or int(row["ordinal_in_type"]) < 1:
            errors.add("invalid_ordinal")
        try:
            parsed = urlsplit(url)
            if (parsed.scheme != "https" or not parsed.hostname or not parsed.fragment
                    or parsed.username is not None or parsed.password is not None or any(c.isspace() for c in url)):
                errors.add("invalid_source_url")
        except ValueError:
            errors.add("invalid_source_url")
        if url in urls:
            errors.add("duplicate_source_url")
        urls.add(url)
    for ident, row in identifiers.items():
        parent = row["parent_source_index_id"]
        if parent and parent not in identifiers:
            errors.add("missing_parent")
        seen = {ident}
        while parent in identifiers:
            if parent in seen:
                errors.add("parent_cycle")
                break
            seen.add(parent)
            parent = identifiers[parent]["parent_source_index_id"]
    return errors


class StorySourceIndexTests(unittest.TestCase):
    def fixture(self):
        base = {field: "" for field in REQUIRED}
        root = {**base, "source_index_id": "Example:obj:001", "scope": "main", "chapter": "1",
                "segment": "Example", "route": "common", "heading_type": "objective_heading",
                "ordinal_in_type": "1", "source_url": "https://example.org/story#first",
                "mapping_status": "canonical_mapped", "required_for_solo": "required", "runtime_status": "native_verified"}
        child = {**root, "source_index_id": "Example:sce:001", "heading_type": "scene_location_heading",
                 "parent_source_index_id": root["source_index_id"], "source_url": "https://example.org/story#second"}
        return [root, child]

    def test_committed_index_structure(self):
        with (ROOT / "docs/story-source-index.csv").open(encoding="utf-8-sig", newline="") as stream:
            rows = list(csv.DictReader(stream, strict=True))
        self.assertEqual(validate(rows), set())

    def test_valid_fixture_allows_future_mapping_and_runtime_updates(self):
        self.assertEqual(validate(self.fixture()), set())

    def test_invalid_fixtures(self):
        cases = (
            ("source_index_id", "Example:obj:001", "duplicate_tracking_id"),
            ("source_index_id", "not an ID", "tracking_id_format"),
            ("scope", "unknown", "unknown_category"),
            ("heading_type", "unknown", "unknown_category"),
            ("ordinal_in_type", "0", "invalid_ordinal"),
            ("source_url", "https://example.org/story#first", "duplicate_source_url"),
            ("source_url", "file:///private/path", "invalid_source_url"),
            ("source_url", "https://user:password@example.org/story#x", "invalid_source_url"),
            ("parent_source_index_id", "Missing:obj:999", "missing_parent"),
            ("parent_source_index_id", "Example:sce:001", "parent_cycle"),
        )
        for field, value, error in cases:
            with self.subTest(field=field, value=value):
                rows = self.fixture()
                rows[1][field] = value
                self.assertIn(error, validate(rows))

    def test_empty_missing_columns_and_indirect_cycle(self):
        self.assertEqual(validate([]), {"empty_index"})
        self.assertIn("row_shape", validate([{}]))
        rows = self.fixture()
        rows[0]["parent_source_index_id"] = rows[1]["source_index_id"]
        self.assertIn("parent_cycle", validate(rows))
        broken = copy.deepcopy(rows)
        broken[0][None] = ["unexpected column"]
        self.assertIn("row_shape", validate(broken))


if __name__ == "__main__":
    unittest.main()
