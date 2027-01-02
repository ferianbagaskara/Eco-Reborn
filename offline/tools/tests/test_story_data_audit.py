"""Synthetic tables only: no client, game archives, network or executables."""
import codecs
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch


TOOL = Path(__file__).resolve().parents[1] / "Audit-StoryData.py"
spec = importlib.util.spec_from_file_location("story_data_audit", TOOL)
tool = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tool)


class StoryDataAuditTests(unittest.TestCase):
    def setUp(self):
        work = Path(__file__).resolve().parent / ".work"
        work.mkdir(exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(prefix="story-audit-fixture-", dir=work)
        # Keep tests under the checkout, not Windows' default C: temp directory.
        self.root = Path(self.temp.name).resolve()
        self.source = self.root / "export"
        self.table = self.source / "table"
        self.table.mkdir(parents=True)

    def tearDown(self):
        self.temp.cleanup()

    def write(self, text, name="npc.csv", encoding="cp932"):
        raw = text.encode(encoding)
        (self.table / name).write_bytes(raw)
        return raw

    def audit(self, tables=("npc.csv",), terms=(), **kwargs):
        return tool.audit(self.source, tables, terms, **kwargs)

    def cli(self, *args):
        return subprocess.run([sys.executable, "-B", str(TOOL), "--source", str(self.source), *args],
                              text=True, capture_output=True, check=False)

    def test_cli_metadata_counts_hash_and_source_unchanged(self):
        raw = self.write('10,Hidden dialogue\r\n20,"two\nlines"\r\n\r\n30,Hidden dialogue\r\n')
        before = (self.table / "npc.csv").stat()
        process = self.cli("--table", "npc.csv", "--match", "Hidden dialogue")
        self.assertEqual(process.returncode, 0, process.stdout + process.stderr)
        report = json.loads(process.stdout)
        table = report["tables"][0]
        self.assertEqual(table["sha256"], hashlib.sha256(raw).hexdigest())
        self.assertEqual(table["bytes"], len(raw))
        self.assertEqual(table["logical_records_seen"], 4)
        self.assertEqual(table["blank_records_seen"], 1)
        self.assertEqual(table["nonblank_records_seen"], 3)
        self.assertEqual(table["nonblank_width_histogram"], [{"columns": 2, "records": 3}])
        self.assertEqual(table["numeric_column_profiles"], [{
            "column_index": 0, "present_records": 3, "nonempty_cells": 3,
            "unsigned_decimal_cells": 3, "distinct_numeric_values_lower_bound": 3,
            "distinct_count_exact": True, "all_records_unsigned_decimal": True, "unique_numeric_values": True,
        }])
        self.assertEqual(table["exact_cell_matches"], [{"term_index": 1, "matching_cells": 2, "matching_records": 2}])
        self.assertNotIn("Hidden dialogue", process.stdout + process.stderr)
        self.assertNotIn(str(self.root), process.stdout + process.stderr)
        self.assertEqual((self.table / "npc.csv").read_bytes(), raw)
        self.assertEqual((self.table / "npc.csv").stat().st_mtime_ns, before.st_mtime_ns)
        self.assertEqual(list(self.source.iterdir()), [self.table])

    def test_header_comments_and_uneven_rows_are_not_guessed_away(self):
        self.write('id,name\n# explanatory\n1,a\n2,b,extra\n// remark\n')
        table = self.audit()["tables"][0]
        self.assertEqual(table["nonblank_records_seen"], 5)
        self.assertEqual(table["shape"], "ragged_review_required")
        self.assertEqual(table["nonblank_width_histogram"], [{"columns": 1, "records": 2}, {"columns": 2, "records": 2}, {"columns": 3, "records": 1}])
        self.assertFalse(table["numeric_column_profiles"][0]["all_records_unsigned_decimal"])

    def test_exact_cells_only_and_each_term_has_independent_counts(self):
        self.write('1,Target,Target\n2,target\n3, Target\n4,Target suffix\n5,目的\n')
        table = self.audit(terms=("Target", "目的", "not found"))["tables"][0]
        self.assertEqual([(x["matching_cells"], x["matching_records"]) for x in table["exact_cell_matches"]], [(2, 1), (1, 1), (0, 0)])
        serialized = json.dumps(table, ensure_ascii=False)
        for text in ("Target", "目的", "not found"):
            self.assertNotIn(text, serialized)

    def test_numeric_ids_are_only_profiles_no_values_and_leading_zero_duplicates(self):
        self.write('000123456,1\n123456,2\n-1,3\n１,4\n')
        columns = self.audit()["tables"][0]["numeric_column_profiles"]
        self.assertEqual(columns[0]["unsigned_decimal_cells"], 2)
        self.assertEqual(columns[0]["distinct_numeric_values_lower_bound"], 1)
        self.assertFalse(columns[0]["unique_numeric_values"])
        self.assertNotIn("123456", json.dumps(columns))

    def test_distinct_bound_does_not_claim_uniqueness(self):
        self.write("1,a\n2,b\n3,c\n")
        with patch.object(tool, "MAX_DISTINCT", 2):
            column = self.audit()["tables"][0]["numeric_column_profiles"][0]
        self.assertFalse(column["distinct_count_exact"])
        self.assertEqual(column["distinct_numeric_values_lower_bound"], 2)
        self.assertIsNone(column["unique_numeric_values"])

    def test_bom_encodings_and_explicit_bomless_utf8(self):
        for encoding, expected in (("utf-8-sig", "utf-8-sig"), ("utf-16", "utf-16le")):
            with self.subTest(encoding=encoding):
                self.write("1,日本語\n", encoding=encoding)
                row = self.audit(terms=("日本語",))["tables"][0]
                self.assertEqual(row["encoding"], expected)
                self.assertEqual(row["encoding_basis"], "bom")
                self.assertEqual(row["exact_cell_matches"][0]["matching_cells"], 1)
        (self.table / "npc.csv").write_bytes(codecs.BOM_UTF16_BE + "1,日本語\n".encode("utf-16be"))
        self.assertEqual(self.audit()["tables"][0]["encoding"], "utf-16be")
        self.write("1,日本語\n", encoding="utf-8")
        row = self.audit(bomless="utf-8")["tables"][0]
        self.assertEqual(row["encoding_basis"], "configured_not_detected")
        self.assertEqual(row["encoding"], "utf-8")

    def test_bad_encodings_nul_and_xml_emit_no_contents(self):
        for raw, status in ((b'1,\x81\x30', "decode_error"), (b'1,\0secret', "nul_character"),
                            (b'<?xml version="1.0"?><secret/>', "unsupported_format"),
                            ("1,secret".encode("utf-32"), "unsupported_encoding")):
            with self.subTest(status=status):
                (self.table / "npc.csv").write_bytes(raw)
                report = self.audit()
                self.assertFalse(report["audit_complete"])
                self.assertEqual(report["tables"][0]["status"], status)
                self.assertNotIn("secret", json.dumps(report))

    def test_malformed_csv_is_partial_not_a_successful_count(self):
        self.write('1,valid\n2,"private unfinished\n')
        report = self.audit()
        row = report["tables"][0]
        self.assertFalse(report["audit_complete"])
        self.assertFalse(row["rows_complete"])
        self.assertEqual(row["status"], "csv_error")
        self.assertEqual(row["nonblank_records_seen"], 1)
        self.assertEqual(row["error_physical_line"], 2)
        self.assertNotIn("private", json.dumps(row))

    def test_empty_and_missing_tables_and_default_selection(self):
        self.write("\n,,\n")
        report = self.audit(("npc.csv", "quest.csv"))
        self.assertEqual([row["status"] for row in report["tables"]], ["empty", "missing"])
        process = self.cli()
        self.assertEqual(process.returncode, 1)
        report = json.loads(process.stdout)
        self.assertEqual(report["selected_table_count"], len(tool.TABLES))
        self.assertIn("table/storyfield_talk.csv", [row["file"] for row in report["tables"]])

    def test_case_alias_is_reported_and_duplicate_variants_not_read(self):
        self.write("1,value", name="NPC.CSV")
        self.assertFalse(self.audit()["tables"][0]["filename_case_matches"])
        # Windows/macOS may use a case-insensitive filesystem; inject the listing
        # for duplicate variants, ensuring the code refuses before opening either.
        from contextlib import contextmanager
        @contextmanager
        def duplicate_listing(source):
            yield self.table, self.table.stat(), None, ["npc.csv", "NPC.CSV"]
        with patch.object(tool, "table_directory", duplicate_listing), patch.object(tool, "read_table") as read:
            row = self.audit()["tables"][0]
        self.assertEqual(row["status"], "ambiguous_case_variants")
        read.assert_not_called()

    def test_unrelated_files_subdirectories_and_names_are_not_read_or_reported(self):
        self.write("1,value")
        (self.table / "private-user-name.txt").write_bytes(b"secret")
        (self.table / "nested").mkdir()
        (self.table / "nested" / "quest.csv").write_text("secret")
        report = self.audit(("npc.csv", "quest.csv"))
        self.assertEqual(report["tables"][1]["status"], "missing")
        self.assertNotIn("private-user-name", json.dumps(report))
        self.assertNotIn("secret", json.dumps(report))

    def test_directory_instead_of_table_is_rejected(self):
        (self.table / "npc.csv").mkdir()
        self.assertEqual(self.audit()["tables"][0]["status"], "unsafe_file")

    def test_hardlinked_file_is_rejected(self):
        original = self.root / "private.txt"
        original.write_text("secret")
        os.link(original, self.table / "npc.csv")
        self.assertEqual(self.audit()["tables"][0]["status"], "unsafe_file")

    def symlink(self, target, link, directory=False):
        try:
            os.symlink(target, link, target_is_directory=directory)
        except OSError:
            self.skipTest("OS permission does not allow fixture symlinks")

    def test_symlink_file_is_rejected_without_reading(self):
        original = self.root / "private.txt"
        original.write_text("secret")
        self.symlink(original, self.table / "npc.csv")
        row = self.audit()["tables"][0]
        self.assertEqual(row["status"], "unsafe_file")
        self.assertNotIn("sha256", row)

    def test_symlink_root_table_and_ancestor_are_rejected(self):
        self.write("1,value")
        linked = self.root / "alias"
        self.symlink(self.source, linked, directory=True)
        with self.assertRaises(tool.AuditError):
            tool.audit(linked, ("npc.csv",))
        with self.assertRaises(tool.AuditError):
            tool.checked_directory(linked / "table")
        self.table.rename(self.source / "original")
        self.symlink(self.source / "original", self.table, directory=True)
        with self.assertRaises(tool.AuditError):
            self.audit()

    def test_windows_reparse_bit_refused_even_when_not_a_symlink(self):
        self.assertTrue(tool.unsafe_link(SimpleNamespace(st_mode=stat.S_IFREG, st_file_attributes=0x400)))
        self.assertFalse(tool.unsafe_link(SimpleNamespace(st_mode=stat.S_IFREG, st_file_attributes=0)))

    def test_changed_file_during_read_is_not_reported_as_verified(self):
        self.write("1,abc\n")
        original = tool.os.read
        changed = False
        def changing_read(fd, count):
            nonlocal changed
            data = original(fd, count)
            if data and not changed:
                changed = True
                with (self.table / "npc.csv").open("ab") as stream:
                    stream.write(b"2,def\n")
            return data
        with patch.object(tool.os, "read", changing_read):
            row = self.audit()["tables"][0]
        self.assertEqual(row["status"], "source_changed")
        self.assertNotIn("sha256", row)

    def test_open_errors_are_sanitized_without_os_messages(self):
        self.write("1,abc\n")
        with patch.object(tool, "read_table", side_effect=PermissionError("secret path")):
            row = self.audit()["tables"][0]
        self.assertEqual(row["status"], "read_error")
        self.assertNotIn("secret path", json.dumps(row))

    def test_size_and_aggregate_budgets(self):
        self.write("1,abc\n")
        self.write("2,def\n", name="quest.csv")
        with patch.object(tool, "MAX_FILE_BYTES", 3):
            self.assertEqual(self.audit()["tables"][0]["status"], "byte_limit")
        with patch.object(tool, "MAX_TOTAL_BYTES", 7):
            report = self.audit(("npc.csv", "quest.csv"))
        self.assertEqual([row["status"] for row in report["tables"]], ["parsed", "byte_limit"])

    def test_record_column_field_and_directory_limits(self):
        self.write("1,abc\n2,def\n")
        with patch.object(tool, "MAX_RECORDS", 1):
            row = self.audit()["tables"][0]
            self.assertEqual(row["status"], "shape_limit")
            self.assertFalse(row["rows_complete"])
            self.assertEqual(row["logical_records_seen"], 1)
        with patch.object(tool, "MAX_COLUMNS", 1):
            self.assertEqual(self.audit()["tables"][0]["status"], "shape_limit")
        old_limit = tool.csv.field_size_limit()
        with patch.object(tool, "MAX_FIELD_CHARS", 2):
            self.assertEqual(self.audit()["tables"][0]["status"], "csv_error")
        self.assertEqual(tool.csv.field_size_limit(), old_limit)
        with patch.object(tool, "MAX_ENTRIES", 0), self.assertRaises(tool.AuditError):
            self.audit()

    def test_cli_errors_never_expose_paths_terms_or_tracebacks(self):
        for args in (("--table", "../../../secret"), ("--match", "private", "--table", "wrong.csv"),
                     ("--source", str(self.root / "secret-missing")), ("--unknown", "secret")):
            process = self.cli(*args)
            self.assertEqual(process.returncode, 2)
            output = process.stdout + process.stderr
            self.assertNotIn("secret", output)
            self.assertNotIn("private", output)
            self.assertNotIn(str(self.root), output)
            self.assertNotIn("Traceback", output)
            self.assertEqual(json.loads(process.stdout)["error"], "audit_failed_invalid_or_unsafe_input")

    def test_invalid_duplicate_or_unbounded_requests(self):
        for tables, terms in ((("npc.csv", "npc.csv"), ()), (("npc.csv",), ("",)),
                              (("npc.csv",), ("a", "a")), (("npc.csv",), ("a" * 257,)),
                              (("npc.csv",), tuple(str(n) for n in range(17)))):
            with self.assertRaises(tool.AuditError):
                self.audit(tables, terms)


if __name__ == "__main__":
    unittest.main()
