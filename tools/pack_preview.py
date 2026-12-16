"""Run a native preview's rules and package only the intended files."""
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile
import sys


def digest(path: Path) -> str:
    with path.open("rb") as source:
        h = sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            h.update(block)
        return h.hexdigest()


def third_party(target: str, features: str = "") -> str:
    """Retain upstream notices for the locked dependency graph, not local paths."""
    command = ["cargo", "metadata", "--locked", "--format-version=1",
               "--filter-platform", target]
    if features:
        command.extend(["--features", features])
    meta = json.loads(subprocess.check_output(command))
    output = ["Accelerated · upstream dependencies", ""]
    for package in sorted(meta["packages"], key=lambda x: (x["name"], x["version"])):
        if not package["source"]:
            continue
        root = Path(package["manifest_path"]).parent
        name, version = package["name"], package["version"]
        output.extend([f"{name} {version}  /  {package['license'] or 'See upstream'}",
                       f"https://crates.io/crates/{name}/{version}"])
        for path in sorted(root.iterdir()):
            if (path.is_file() and not path.is_symlink()
                    and path.name.upper().startswith(("LICENSE", "NOTICE", "COPYING", "LICENCE"))):
                output.extend([path.name, path.read_text(encoding="utf-8", errors="replace")])
        output.append("")
    return "\n".join(output)


def main(target: str, commit: str) -> None:
    if not re.fullmatch(r"[a-z0-9_-]+", target) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError("Expected a Rust target and a full commit SHA")
    exe = "accelerated.exe" if "windows" in target else "accelerated"
    binary = Path("target", "preview", exe)
    smoke = subprocess.check_output([str(binary.resolve()), "--simulate", "--mode",
                                     "break", "--seconds", "5"], timeout=60, text=True)
    if "ticks=600 " not in smoke:
        raise RuntimeError("Expected a five-second simulation")
    print(smoke.strip())
    name = f"accelerated-preview-{target}-{commit[:12]}"
    dist = Path("dist")
    dist.mkdir(exist_ok=True)
    archive = dist / f"{name}.zip"
    manifest = {"name": "Accelerated", "kind": "unsigned development preview",
                "target": target, "commit": commit, "profile": "preview",
                "compiler": subprocess.check_output(["rustc", "--version"],
                                                     text=True).strip(),
                "binary": exe, "sha256": digest(binary), "smoke": "600 simulation ticks"}
    with ZipFile(archive, "w", ZIP_DEFLATED, compresslevel=3) as package:
        package.write(binary, exe)
        package.write("LICENSE")
        package.write("README.md")
        package.writestr("NOTICE.txt", third_party(target))
        package.writestr("build.json", json.dumps(manifest, indent=2) + "\n")
    with ZipFile(archive) as package, TemporaryDirectory() as tmp:
        if package.testzip() or set(package.namelist()) != {exe, "LICENSE", "README.md",
                                                          "NOTICE.txt", "build.json"}:
            raise RuntimeError("Unexpected archive content")
        if digest(Path(package.extract(exe, tmp))) != manifest["sha256"]:
            raise RuntimeError("Extracted binary did not match")
    checksum = f"{digest(archive)}  {archive.name}\n"
    (dist / "SHA256SUMS").write_text(checksum, encoding="ascii")
    print(checksum.strip())


if __name__ == "__main__":
    main(*sys.argv[1:])
