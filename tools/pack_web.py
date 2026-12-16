"""Bundle the actual generated WebGPU output, never a placeholder game."""
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile

from pack_preview import digest, third_party


def main(commit: str) -> None:
    if not re.fullmatch("[a-f0-9]{40}", commit):
        raise ValueError("Commit must be a full git object id")
    target = "wasm32-unknown-unknown"
    source = Path("target/browser")
    files = {
        "accelerated_bg.wasm": source / "accelerated_bg.wasm",
        "accelerated.js": source / "accelerated.js",
        "index.html": Path("web/index.html"),
        "launch.js": Path("web/launch.js"),
        "court.png": Path("docs/media/orbitbreak.png"),
        "README.md": Path("README.md"),
        "LICENSE": Path("LICENSE"),
    }
    for path in (source / "snippets").rglob("*.js"):
        files[path.relative_to(source).as_posix()] = path
    if any(p.is_symlink() or not p.is_file() or p.stat().st_size == 0 for p in files.values()):
        raise RuntimeError("Missing or unsafe preview payload")
    with files["accelerated_bg.wasm"].open("rb") as wasm:
        if wasm.read(8) != b"\0asm\x01\0\0\0":
            raise RuntimeError("Expected a WebAssembly 1 module")
    output = Path("dist/web")
    output.mkdir(exist_ok=True, parents=True)
    archive = output / f"accelerated-webgpu-{commit[:12]}.zip"
    hashes = {name: digest(path) for name, path in files.items()}
    notice = third_party(target, "browser").encode("utf-8")
    hashes["NOTICE.txt"] = sha256(notice).hexdigest()
    manifest = {
        "name": "Accelerated", "target": target, "profile": "preview",
        "kind": "offline WebGPU preview", "commit": commit,
        "compiler": subprocess.check_output(["rustc", "--version"], text=True).strip(),
        "bindgen": subprocess.check_output(["wasm-bindgen", "--version"], text=True).strip(),
        "checks": ["WebAssembly module validation", "JavaScript syntax", "archive hashes"],
        "runtime": "Device, input and GPU verification are separate from packaging.",
        "sha256": hashes,
    }
    with ZipFile(archive, "w", ZIP_DEFLATED, compresslevel=3) as zipped:
        for name, path in files.items():
            zipped.write(path, name)
        zipped.writestr("NOTICE.txt", notice)
        zipped.writestr("build.json", json.dumps(manifest, indent=2) + "\n")
    with ZipFile(archive) as zipped:
        if set(zipped.namelist()) != set(hashes) | {"build.json"} or zipped.testzip():
            raise RuntimeError("Unexpected archive content")
        for name, expected in hashes.items():
            if sha256(zipped.read(name)).hexdigest() != expected:
                raise RuntimeError(f"Archive hash mismatch for {name}")
    checksum = f"{digest(archive)}  {archive.name}\n"
    (output / "SHA256SUMS").write_text(checksum, encoding="ascii")
    print(checksum.strip())


if __name__ == "__main__":
    main(*sys.argv[1:])
