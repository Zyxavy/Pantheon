"""atlas-files: capped Everything CLI (es.exe) and WizTree CLI helper for Atlas."""

from __future__ import annotations

import argparse
import csv
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile


def find_es(model_root: pathlib.Path) -> pathlib.Path | None:
    candidate = model_root / "tools" / "es" / "es.exe"
    if candidate.is_file():
        return candidate
    found = shutil.which("es.exe") or shutil.which("es")
    return pathlib.Path(found) if found else None


def find_wiztree() -> pathlib.Path | None:
    env_path = os.environ.get("WIZTREE_EXE")
    candidates = [
        pathlib.Path(env_path) if env_path else None,
        pathlib.Path(r"C:\Program Files\WizTree\WizTree64.exe"),
        pathlib.Path(r"D:\WizTree\WizTree64.exe"),
    ]
    for c in candidates:
        if c and c.is_file():
            return c
    found = shutil.which("WizTree64.exe")
    return pathlib.Path(found) if found else None


def human_size(num: int) -> str:
    value = float(num)
    for unit in ("B", "KB", "MB", "GB", "TB"):
        if value < 1024.0 or unit == "TB":
            return f"{value:.1f} {unit}" if unit != "B" else f"{int(value)} B"
        value /= 1024.0
    return f"{num} B"


def cmd_find(args: argparse.Namespace, model_root: pathlib.Path) -> int:
    es = find_es(model_root)
    if not es:
        print("Missing es.exe. Install Everything CLI into D:\\Models\\tools\\es\\es.exe.", file=sys.stderr)
        return 1
    terms = [args.query]
    if args.ext:
        terms.append(f"ext:{args.ext.lstrip('.')}")
    cmd = [str(es), "-n", str(args.limit), *terms]
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=15)
    if proc.returncode != 0:
        msg = (proc.stderr or proc.stdout).strip() or f"es.exe exited with code {proc.returncode}"
        if proc.returncode == 8:
            msg = "Everything IPC window not found. Start the Everything desktop app first."
        print(msg, file=sys.stderr)
        return proc.returncode
    lines = [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]
    if args.as_json:
        print(json.dumps({"count": len(lines), "results": lines}, ensure_ascii=False, indent=2))
    else:
        for ln in lines:
            print(ln)
    return 0


def cmd_disk(args: argparse.Namespace) -> int:
    wiz = find_wiztree()
    if not wiz:
        print("WizTree64.exe not found. Set WIZTREE_EXE or install WizTree.", file=sys.stderr)
        return 1
    target = str(pathlib.Path(args.path))
    with tempfile.TemporaryDirectory(prefix="atlas-wiztree-") as tmp:
        csv_path = pathlib.Path(tmp) / "export.csv"
        cmd = [
            str(wiz),
            target,
            f"/export={csv_path}",
            "/admin=0",
            "/sortby=1",
            "/exportfolders=1",
            f"/exportfiles={1 if args.files else 0}",
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=90)
        if proc.returncode != 0 or not csv_path.is_file():
            print((proc.stderr or proc.stdout).strip() or "WizTree export failed.", file=sys.stderr)
            return 1
        rows = []
        with csv_path.open("r", encoding="utf-8-sig", errors="replace", newline="") as f:
            reader = csv.reader(f)
            header = None
            for row in reader:
                if not row:
                    continue
                if header is None:
                    if row[0].strip().lower() == "file name":
                        header = row
                    continue
                if len(row) < 3:
                    continue
                name = row[0].strip()
                try:
                    size = int(row[1])
                except ValueError:
                    continue
                if name.rstrip("\\").lower() == target.rstrip("\\").lower():
                    continue
                rows.append({"path": name, "bytes": size, "size": human_size(size)})
        rows.sort(key=lambda r: r["bytes"], reverse=True)
        rows = rows[: args.top]
    if args.as_json:
        print(json.dumps({"target": target, "top": rows}, ensure_ascii=False, indent=2))
    else:
        for r in rows:
            print(f"{r['size']:>10}  {r['path']}")
    return 0


def main() -> int:
    model_root = pathlib.Path(__file__).resolve().parents[2]
    parser = argparse.ArgumentParser(description="Capped Everything CLI and WizTree CLI helper for Atlas.")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_find = sub.add_parser("find", help="Search filenames via Everything CLI (es.exe).")
    p_find.add_argument("query", help="Filename query")
    p_find.add_argument("--ext", help="Optional file extension filter (e.g. pdf)")
    p_find.add_argument("--limit", type=int, default=20, help="Max results (default: 20)")
    p_find.add_argument("--json", action="store_true", dest="as_json", help="Emit JSON output")

    p_disk = sub.add_parser("disk", help="Show top largest folders/files via WizTree64 CLI.")
    p_disk.add_argument("path", nargs="?", default="D:\\", help="Drive or folder to scan (default: D:\\)")
    p_disk.add_argument("--top", type=int, default=15, help="Max entries to show (default: 15)")
    p_disk.add_argument("--files", action="store_true", help="Include individual files as well as folders")
    p_disk.add_argument("--json", action="store_true", dest="as_json", help="Emit JSON output")

    args = parser.parse_args()
    if args.cmd == "find":
        return cmd_find(args, model_root)
    if args.cmd == "disk":
        return cmd_disk(args)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
