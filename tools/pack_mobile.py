"""Package only fully linked mobile binaries. No credentials, signing or deployment."""
from hashlib import sha256
import json
from pathlib import Path
import plistlib
import re
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile

from pack_preview import digest, third_party

ANDROID = "aarch64-linux-android"
IOS = "aarch64-apple-ios"
SIMULATOR = "aarch64-apple-ios-sim"


def android(root: Path, tools: Path, temp: Path) -> Path:
    lib = root / "libaccelerated.so"
    with lib.open("rb") as src:
        header = src.read(20)
        if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\xb7\0":
            raise RuntimeError("Expected an ARM64 ELF shared library")
    inner = "lib/arm64-v8a/libaccelerated.so"
    with ZipFile("target/base.apk", "a") as apk:
        apk.write(lib, inner, compress_type=ZIP_STORED)
    path = temp / "accelerated-unsigned.apk"
    subprocess.run([tools / "zipalign", "-P", "16", "4", "target/base.apk", path], check=True)
    subprocess.run([tools / "zipalign", "-c", "-P", "16", "4", path], check=True)
    badging = subprocess.check_output([tools / "aapt2", "dump", "badging", path], text=True)
    if "name='io.github.glitchslayed.accelerated.preview'" not in badging or "uses-permission:" in badging:
        raise RuntimeError("Unexpected Android package name or permission")
    with ZipFile(path) as apk:
        entries = set(apk.namelist())
        if (apk.testzip() or "AndroidManifest.xml" not in entries or inner not in entries
                or any(s.startswith("META-INF/") or s.endswith(".dex") for s in entries)
                or apk.getinfo(inner).compress_type != ZIP_STORED
                or sha256(apk.read(inner)).hexdigest() != digest(lib)):
            raise RuntimeError("Unexpected Android payload")
    return path


def validate_macho(stream, target: str) -> None:
    """Require a thin ARM64 executable explicitly linked for this Apple platform."""
    # mach-o/loader.h: mach_header_64 and the LC_BUILD_VERSION platform field.
    header = stream.read(32)
    if len(header) != 32:
        raise RuntimeError("Missing Mach-O header")
    magic, cpu, _, kind, count, total, _, _ = struct.unpack("<8I", header)
    if (magic, cpu, kind) != (0xFEEDFACF, 0x0100000C, 2):
        raise RuntimeError("Expected an ARM64 Mach-O executable")
    if not 0 < count <= 4096 or total > 8 * 1024 * 1024:
        raise RuntimeError("Invalid load command table")
    commands = stream.read(total)
    platforms = []
    pos = 0
    for _ in range(count):
        if pos + 8 > len(commands):
            raise RuntimeError("Truncated load command")
        command, size = struct.unpack_from("<II", commands, pos)
        if size < 8 or size % 8 or pos + size > len(commands):
            raise RuntimeError("Invalid load command size")
        if command == 0x1D:
            raise RuntimeError("Unexpected code signature")
        if command == 0x32:
            if size < 24:
                raise RuntimeError("Incomplete build version")
            platforms.append(struct.unpack_from("<I", commands, pos + 8)[0])
        pos += size
    if pos != total or platforms != [{IOS: 2, SIMULATOR: 7}[target]]:
        raise RuntimeError(f"Wrong Apple platform for {target}: {platforms}")


def ios(root: Path, target: str, temp: Path) -> dict[str, Path]:
    app = "Accelerated.app/"
    binary = root / "accelerated"
    with binary.open("rb") as stream:
        validate_macho(stream, target)
    if not binary.stat().st_mode & 0o111:
        raise RuntimeError("Missing executable bit")
    platform = "iPhoneOS" if target == IOS else "iPhoneSimulator"
    orientations = ["UIInterfaceOrientationLandscapeLeft", "UIInterfaceOrientationLandscapeRight"]
    info = {
        "CFBundleName": "Accelerated", "CFBundleDisplayName": "Accelerated",
        "CFBundleIdentifier": "io.github.glitchslayed.accelerated.preview",
        "CFBundlePackageType": "APPL", "CFBundleExecutable": "Accelerated",
        "CFBundleShortVersionString": "0.1.0", "CFBundleVersion": "1",
        "CFBundleInfoDictionaryVersion": "6.0", "LSRequiresIPhoneOS": True,
        "CFBundleSupportedPlatforms": [platform], "MinimumOSVersion": "15.0",
        "UIDeviceFamily": [1, 2], "UIRequiresFullScreen": True, "UILaunchScreen": {},
        "UISupportedInterfaceOrientations": orientations,
        "UISupportedInterfaceOrientations~ipad": orientations,
        "UIStatusBarHidden": True, "UIViewControllerBasedStatusBarAppearance": False,
        "UIRequiredDeviceCapabilities": ["arm64", "metal"],
    }
    plist = temp / "Info.plist"
    plist.write_bytes(plistlib.dumps(info))
    subprocess.run(["plutil", "-lint", str(plist)], check=True)
    return {app + "Info.plist": plist, app + "Accelerated": binary}


def main(target: str, commit: str, build_tools: str = "") -> None:
    if target not in (ANDROID, IOS, SIMULATOR) or not re.fullmatch(r"[a-f0-9]{40}", commit):
        raise ValueError("Unsupported target or missing full Git commit")
    root = Path("target") / target / "preview"
    out = Path("dist/mobile")
    out.mkdir(parents=True, exist_ok=True)
    archive = out / f"accelerated-unsigned-{target}-{commit[:12]}.zip"
    with TemporaryDirectory() as tmp:
        temp = Path(tmp)
        if target == ANDROID:
            if not build_tools:
                raise ValueError("Missing Android build tools")
            apk = android(root, Path(build_tools), temp)
            files = {apk.name: apk}
        else:
            files = ios(root, target, temp)
        notice = temp / "NOTICE.txt"
        notice.write_text(third_party(target, "handheld" if target == ANDROID else ""), encoding="utf-8")
        files.update({"NOTICE.txt": notice, "LICENSE": Path("LICENSE"),
                      "PREVIEWS.md": Path("docs/PREVIEWS.md")})
        if any(p.is_symlink() or not p.is_file() or not p.stat().st_size for p in files.values()):
            raise RuntimeError("Missing or unsafe payload")
        hashes = {name: digest(p) for name, p in files.items()}
        manifest = {
            "target": target, "profile": "preview", "commit": commit,
            "compiler": subprocess.check_output(["rustc", "--version"], text=True).strip(),
            "kind": "unsigned development package", "multiplayer": False,
            "device_validation": "Not tested on physical hardware. Not a signed install.",
            "sha256": hashes,
        }
        with ZipFile(archive, "w", ZIP_DEFLATED, compresslevel=3) as zipped:
            for name, path in files.items():
                zipped.write(path, name)
            zipped.writestr("build.json", json.dumps(manifest, indent=2) + "\n")
    with ZipFile(archive) as zipped:
        if set(zipped.namelist()) != set(hashes) | {"build.json"} or zipped.testzip():
            raise RuntimeError("Unexpected archive content")
        for name, expected in hashes.items():
            if sha256(zipped.read(name)).hexdigest() != expected:
                raise RuntimeError(f"Archive hash mismatch for {name}")
    checksum = f"{digest(archive)}  {archive.name}\n"
    (out / "SHA256SUMS").write_text(checksum, encoding="ascii")
    print(checksum.strip())


if __name__ == "__main__":
    main(*sys.argv[1:])
