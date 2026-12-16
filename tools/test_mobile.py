"""Isolated format tests; no working executable or Apple SDK required."""
from io import BytesIO
from struct import pack
import unittest

from pack_mobile import IOS, SIMULATOR, validate_macho


def header(platform: int, cpu: int = 0x0100000C, signed: bool = False) -> bytes:
    commands = pack("<6I", 0x32, 24, platform, 15 << 16, 0, 0)
    if signed:
        commands += pack("<4I", 0x1D, 16, 0, 0)
    return pack("<8I", 0xFEEDFACF, cpu, 0, 2, 1 + int(signed), len(commands), 0, 0) + commands


class HeaderTests(unittest.TestCase):
    def test_device_and_simulator_are_distinct(self):
        for platform, target, other in [(2, IOS, SIMULATOR), (7, SIMULATOR, IOS)]:
            data = header(platform)
            validate_macho(BytesIO(data), target)
            with self.assertRaises(RuntimeError):
                validate_macho(BytesIO(data), other)

    def test_unsigned_arm64_only(self):
        for data in (header(2, signed=True), header(2, cpu=0x01000007), header(1)):
            with self.assertRaises(RuntimeError):
                validate_macho(BytesIO(data), IOS)

    def test_rejects_incomplete_headers_and_commands(self):
        data = header(2)
        for end in range(len(data)):
            with self.assertRaises(RuntimeError):
                validate_macho(BytesIO(data[:end]), IOS)


if __name__ == "__main__":
    unittest.main()
