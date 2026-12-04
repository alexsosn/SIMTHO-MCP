"""Verify the native candidate archive and smoke-test its extracted executable.

No provider access; only the expected executable is extracted to a temporary directory.
"""
import argparse
import hashlib
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile


TARGETS = (
    "x86_64-unknown-linux-gnu", "aarch64-apple-darwin",
    "x86_64-apple-darwin", "x86_64-pc-windows-msvc",
)


def verify_archive(binary, target, out, root):
    name = "simtho-mcp.exe" if target.endswith("windows-msvc") else "simtho-mcp"
    archives = list(out.glob("*.zip"))
    if len(archives) != 1 or binary.name != name:
        raise ValueError("Expected one candidate archive and the native executable")
    archive = archives[0]
    if not archive.name.startswith("simtho-mcp-") or not archive.name.endswith(f"-{target}.zip"):
        raise ValueError("Archive name does not match target")
    checksum = archive.with_suffix(".zip.sha256")
    expected = f"{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n"
    if checksum.read_text(encoding="ascii") != expected:
        raise ValueError("Archive SHA-256 mismatch")
    expected_files = {
        name: binary,
        "LICENSE": root / "LICENSE",
        "README.md": root / "README.md",
    }
    expected_files.update({"docs/" + p.name: p for p in (root / "docs").glob("*.md")})
    with zipfile.ZipFile(archive) as z:
        names = z.namelist()
        if len(names) != len(expected_files) or set(names) != set(expected_files):
            raise ValueError("Unexpected or duplicate archive members")
        if z.testzip() is not None:
            raise ValueError("Archive CRC mismatch")
        for member, source in expected_files.items():
            entry = z.getinfo(member)
            if entry.file_size != source.stat().st_size or z.read(entry) != source.read_bytes():
                raise ValueError(f"Packaged file differs from source: {member}")
        if (z.getinfo(name).external_attr >> 16) & 0o111 != 0o111:
            raise ValueError("Packaged executable lacks executable mode")
        return archive.name, z.read(name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--target", required=True, choices=TARGETS)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    archive, executable = verify_archive(args.binary, args.target, args.out, root)
    with tempfile.TemporaryDirectory(prefix="simtho-candidate-") as directory:
        path = Path(directory) / args.binary.name
        path.write_bytes(executable)
        path.chmod(0o755)
        subprocess.run([sys.executable, str(root / "scripts" / "smoke.py"), str(path)],
                       check=True, timeout=180)
    print(f"Verified SHA-256, CRC, exact contents, permissions and extracted offline MCP: {archive}")


if __name__ == "__main__":
    main()
