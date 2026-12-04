"""Package a native, already-tested executable; no publication or network calls."""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess
import zipfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--target", required=True, choices=[
        "x86_64-unknown-linux-gnu", "aarch64-apple-darwin",
        "x86_64-apple-darwin", "x86_64-pc-windows-msvc",
    ])
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    version = subprocess.run([str(args.binary.resolve()), "--version"], check=True,
                             capture_output=True, text=True, encoding="utf-8", timeout=10).stdout.strip()
    match = re.fullmatch(r"simtho-mcp ([0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.-]+)?)", version)
    if not match:
        raise SystemExit("Unexpected executable version")
    name = "simtho-mcp" + (".exe" if args.target.endswith("windows-msvc") else "")
    if args.binary.name != name:
        raise SystemExit("Unexpected executable name")
    root = Path(__file__).resolve().parent.parent
    args.out.mkdir(parents=True, exist_ok=True)
    archive = args.out / f"simtho-mcp-{match[1]}-{args.target}.zip"
    files = [(args.binary, name, 0o755),
             (root / "LICENSE", "LICENSE", 0o644),
             (root / "README.md", "README.md", 0o644)]
    files += [(path, "docs/" + path.name, 0o644) for path in sorted((root / "docs").glob("*.md"))]
    with zipfile.ZipFile(archive, "x", compression=zipfile.ZIP_DEFLATED) as z:
        for path, dest, mode in files:
            entry = zipfile.ZipInfo(dest)
            entry.create_system = 3
            entry.external_attr = (0o100000 | mode) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(entry, path.read_bytes())
    checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_suffix(".zip.sha256").write_text(f"{checksum}  {archive.name}\n", encoding="ascii")
    print(archive.name)


if __name__ == "__main__":
    main()
