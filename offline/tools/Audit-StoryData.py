#!/usr/bin/env python3
"""Read-only, metadata-only audit of Export-ClientText's local table/ output.

This is not a story parser, schema detector, authenticity check or malware scan.
No table text, cell values, inferred entity IDs, search terms or paths are emitted.
Run against a stable private export; never run an exporter/editor concurrently.
"""

import argparse
import codecs
from collections import Counter
from contextlib import contextmanager
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import re
import stat
import sys


TABLES = (
    "naviinfo.csv", "naviinfo_category.csv", "storyfield_capture.csv",
    "storyfield_castinfo.csv", "storyfield_talk.csv", "storyfield_map_wall.csv",
    "sync_data.csv", "combat_npc.csv", "npc.csv", "npc2.csv", "npcgrp.csv",
    "mapname.csv", "map_info.csv", "sub_map_tbl.csv", "autorun_submap.csv",
    "monster.csv", "quest.csv", "item.csv", "item2.csv", "item3.csv",
    "item4.csv", "item5.csv", "item6.csv", "item7.csv",
)
MAX_FILE_BYTES = 64 * 1024 * 1024
MAX_TOTAL_BYTES = 256 * 1024 * 1024
MAX_ENTRIES = 4096
MAX_RECORDS = 250000
MAX_COLUMNS = 256
MAX_FIELD_CHARS = 65536
MAX_DISTINCT = 1024
MAX_TERMS = 16
DECIMAL = re.compile(r"[0-9]{1,20}\Z", re.ASCII)


class AuditError(Exception):
    """Only fixed error codes may leave the tool; never stringify OS errors."""


def identity(info):
    return info.st_dev, info.st_ino


def unsafe_link(info):
    return stat.S_ISLNK(info.st_mode) or bool(
        getattr(info, "st_file_attributes", 0) & 0x400  # Windows reparse point
    )


def windows_fixed_drive(path):
    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    drive_type = kernel.GetDriveTypeW
    drive_type.argtypes = [wintypes.LPCWSTR]
    drive_type.restype = wintypes.UINT
    if drive_type(path.anchor) != 3:  # DRIVE_FIXED; not mapped, removable or unknown
        raise AuditError("unsafe_path")


def checked_directory(path):
    # Do not resolve() first: that would hide a link in the supplied path.
    if ".." in path.parts or str(path).startswith(("\\\\", "//")):
        raise AuditError("unsafe_path")
    path = path.absolute()
    if os.name == "nt":
        windows_fixed_drive(path)
    for part in (*reversed(path.parents), path):
        info = part.lstat()
        if unsafe_link(info) or not stat.S_ISDIR(info.st_mode):
            raise AuditError("unsafe_path")
    return path, path.lstat()


def windows_handle_path_matches(fd, path):
    """Check the opened handle before reading; reject intermediate reparse races."""
    import ctypes
    from ctypes import wintypes
    import msvcrt

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    final_name = kernel.GetFinalPathNameByHandleW
    final_name.argtypes = [wintypes.HANDLE, wintypes.LPWSTR, wintypes.DWORD, wintypes.DWORD]
    final_name.restype = wintypes.DWORD
    handle = msvcrt.get_osfhandle(fd)
    size = final_name(handle, None, 0, 0)
    if not size or size > 32768:
        raise AuditError("unsafe_path")
    buffer = ctypes.create_unicode_buffer(size + 1)
    actual_size = final_name(handle, buffer, len(buffer), 0)
    if not actual_size or actual_size >= len(buffer):
        raise AuditError("unsafe_path")
    expected = "\\\\?\\" + str(path)
    if os.path.normcase(buffer.value) != os.path.normcase(expected):
        raise AuditError("unsafe_path")


@contextmanager
def table_directory(source):
    root, root_info = checked_directory(Path(source))
    folder, folder_info = checked_directory(root / "table")
    fd = None
    try:
        if os.name != "nt":
            flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
            root_fd = os.open(root, flags)
            try:
                if identity(os.fstat(root_fd)) != identity(root_info):
                    raise AuditError("source_changed")
                fd = os.open("table", flags, dir_fd=root_fd)
            finally:
                os.close(root_fd)
            if identity(os.fstat(fd)) != identity(folder_info):
                raise AuditError("source_changed")
        names = []
        with os.scandir(fd if fd is not None else folder) as entries:
            for entry in entries:
                if len(names) >= MAX_ENTRIES:
                    raise AuditError("directory_limit")
                names.append(entry.name)
        yield folder, folder_info, fd, names
        # Fail the whole audit if a directory was swapped while auditing.
        _, after_root = checked_directory(root)
        _, after_folder = checked_directory(folder)
        if identity(after_root) != identity(root_info) or identity(after_folder) != identity(folder_info):
            raise AuditError("source_changed")
    finally:
        if fd is not None:
            os.close(fd)


def read_table(folder, directory_info, directory_fd, name, budget):
    path = folder / name
    before = (os.stat(name, dir_fd=directory_fd, follow_symlinks=False)
              if directory_fd is not None else path.lstat())
    if unsafe_link(before) or not stat.S_ISREG(before.st_mode) or before.st_nlink != 1:
        raise AuditError("unsafe_file")
    if before.st_dev != directory_info.st_dev:
        raise AuditError("unsafe_file")
    if before.st_size > MAX_FILE_BYTES or before.st_size > budget:
        raise AuditError("byte_limit")
    flags = os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_NONBLOCK", 0)
    fd = os.open(name if directory_fd is not None else path, flags, dir_fd=directory_fd)
    try:
        opened = os.fstat(fd)
        if identity(opened) != identity(before) or not stat.S_ISREG(opened.st_mode) or opened.st_nlink != 1:
            raise AuditError("source_changed")
        if os.name == "nt":
            windows_handle_path_matches(fd, path)
        chunks, size = [], 0
        while True:
            chunk = os.read(fd, min(65536, min(MAX_FILE_BYTES, budget) + 1 - size))
            if not chunk:
                break
            size += len(chunk)
            if size > MAX_FILE_BYTES or size > budget:
                raise AuditError("byte_limit")
            chunks.append(chunk)
        after = os.fstat(fd)
        if (after.st_size, after.st_mtime_ns, after.st_ctime_ns) != (opened.st_size, opened.st_mtime_ns, opened.st_ctime_ns):
            raise AuditError("source_changed")
        return b"".join(chunks)
    finally:
        os.close(fd)


def decode(raw, bomless):
    if raw.startswith((codecs.BOM_UTF32_LE, codecs.BOM_UTF32_BE)):
        raise AuditError("unsupported_encoding")
    if raw.startswith(codecs.BOM_UTF8):
        return raw.decode("utf-8-sig"), "utf-8-sig", "bom"
    if raw.startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE)):
        label = "utf-16le" if raw.startswith(codecs.BOM_UTF16_LE) else "utf-16be"
        return raw.decode("utf-16"), label, "bom"
    return raw.decode(bomless), bomless, "configured_not_detected"


def profile(raw, terms, bomless):
    result = {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest(), "status": "parsed"}
    try:
        text, encoding, basis = decode(raw, bomless)
    except UnicodeError:
        result.update(status="decode_error", rows_complete=False)
        return result
    except AuditError as error:
        result.update(status=error.args[0], rows_complete=False)
        return result
    result.update(encoding=encoding, encoding_basis=basis)
    if text.lstrip().startswith(("<?xml", "<")):
        result.update(status="unsupported_format", rows_complete=False)
        return result
    if "\0" in text:
        result.update(status="nul_character", rows_complete=False)
        return result
    widths, columns, matches = Counter(), [], [{"term_index": n + 1, "matching_cells": 0, "matching_records": 0} for n in range(len(terms))]
    records, nonblank, blank = 0, 0, 0
    previous_limit = csv.field_size_limit()
    csv.field_size_limit(MAX_FIELD_CHARS)
    reader = csv.reader(io.StringIO(text, newline=""), strict=True)
    try:
        for row in reader:
            if records >= MAX_RECORDS or len(row) > MAX_COLUMNS:
                result["status"] = "shape_limit"
                break
            records += 1
            if not row or all(cell == "" for cell in row):
                blank += 1
                continue
            nonblank += 1
            widths[len(row)] += 1
            while len(columns) < len(row):
                columns.append({"present": 0, "nonempty": 0, "unsigned_decimal": 0, "values": set(), "capped": False})
            for index, cell in enumerate(row):
                col = columns[index]
                col["present"] += 1
                col["nonempty"] += bool(cell)
                if DECIMAL.fullmatch(cell):
                    col["unsigned_decimal"] += 1
                    # Numeric equivalence: 001 and 1 are not two distinct IDs.
                    value = int(cell)
                    if value not in col["values"]:
                        if len(col["values"]) < MAX_DISTINCT:
                            col["values"].add(value)
                        else:
                            col["capped"] = True
            for term, match in zip(terms, matches):
                count = row.count(term)
                match["matching_cells"] += count
                match["matching_records"] += bool(count)
    except csv.Error:
        result.update(status="csv_error", error_physical_line=reader.line_num)
    finally:
        csv.field_size_limit(previous_limit)
    profiles = []
    for index, col in enumerate(columns):
        if not col["unsigned_decimal"]:
            continue
        profiles.append({
            "column_index": index, "present_records": col["present"], "nonempty_cells": col["nonempty"],
            "unsigned_decimal_cells": col["unsigned_decimal"], "distinct_numeric_values_lower_bound": len(col["values"]),
            "distinct_count_exact": not col["capped"],
            "all_records_unsigned_decimal": col["unsigned_decimal"] == nonblank,
            "unique_numeric_values": None if col["capped"] else len(col["values"]) == col["unsigned_decimal"],
        })
    if result["status"] == "parsed" and nonblank == 0:
        result["status"] = "empty"
    result.update(
        rows_complete=result["status"] in ("parsed", "empty"), logical_records_seen=records,
        nonblank_records_seen=nonblank, blank_records_seen=blank,
        nonblank_width_histogram=[{"columns": width, "records": count} for width, count in sorted(widths.items())],
        shape="empty" if not widths else ("uniform" if len(widths) == 1 else "ragged_review_required"),
        numeric_column_profiles=profiles, exact_cell_matches=matches,
    )
    return result


def audit(source, tables=TABLES, terms=(), bomless="cp932"):
    if (not tables or len(set(tables)) != len(tables) or any(name not in TABLES for name in tables)
            or len(terms) > MAX_TERMS or any(not isinstance(term, str) or not term or len(term) > 256 for term in terms)
            or len(set(terms)) != len(terms) or bomless not in ("cp932", "utf-8")):
        raise AuditError("invalid_arguments")
    findings, consumed = [], 0
    with table_directory(source) as (folder, info, fd, names):
        for name in tables:
            matches = [actual for actual in names if actual.casefold() == name]
            row = {"file": "table/" + name}
            if not matches:
                row["status"] = "missing"
            elif len(matches) > 1:
                row.update(status="ambiguous_case_variants", matching_file_count=len(matches))
            else:
                try:
                    raw = read_table(folder, info, fd, matches[0], MAX_TOTAL_BYTES - consumed)
                    consumed += len(raw)
                    row.update(profile(raw, terms, bomless))
                    row["filename_case_matches"] = matches[0] == name
                except AuditError as error:
                    row["status"] = error.args[0]
                except OSError:
                    row["status"] = "read_error"
            findings.append(row)
    complete = all(row["status"] == "parsed" for row in findings)
    return {
        "report_version": 1, "audit_complete": complete,
        "scope": "selected exported client tables only; no story coverage or entity count claim",
        "schema_policy": "unknown; no header/comment rows removed; numeric columns are candidates, not verified IDs",
        "match_policy": "case-sensitive exact whole cell; no trimming/normalization; term_index is command order; no terms or values emitted",
        "privacy": "metadata only; keep local; hashes/counts are not an authenticity or safety certificate",
        "limits": {"file_bytes": MAX_FILE_BYTES, "total_bytes": MAX_TOTAL_BYTES, "directory_entries": MAX_ENTRIES,
                   "logical_records_per_file": MAX_RECORDS, "columns": MAX_COLUMNS, "field_chars": MAX_FIELD_CHARS,
                   "distinct_values_per_column": MAX_DISTINCT},
        "selected_table_count": len(tables), "read_bytes": consumed, "tables": findings,
    }


class SafeParser(argparse.ArgumentParser):
    def error(self, message):
        # argparse normally echoes an invalid argument (possibly a path or term).
        raise AuditError("invalid_arguments")


def main(argv=None):
    parser = SafeParser(prog="Audit-StoryData.py", description=__doc__)
    parser.add_argument("--source", required=True, help="private Export-ClientText output root containing table/")
    parser.add_argument("--table", action="append", choices=TABLES, help="audit only this allowlisted filename; repeatable; default: all")
    parser.add_argument("--match", action="append", default=[], help="exact cell to count; repeatable, counts only (terms may remain in shell history)")
    parser.add_argument("--bomless-encoding", choices=("cp932", "utf-8"), default="cp932", help="explicit BOM-less decoding convention, not automatic detection")
    try:
        args = parser.parse_args(argv)
        result = audit(args.source, args.table or TABLES, args.match, args.bomless_encoding)
    except (AuditError, OSError, ValueError):
        print(json.dumps({"report_version": 1, "audit_complete": False, "error": "audit_failed_invalid_or_unsafe_input"}))
        return 2
    print(json.dumps(result, ensure_ascii=True, indent=2))
    return 0 if result["audit_complete"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
