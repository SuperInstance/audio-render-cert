#!/usr/bin/env python3
"""Independent M2-115 / digest oracle. Does not import the Rust crate."""

from __future__ import annotations

import hashlib
import sys


def max_value(bits: int) -> int:
    if bits <= 0 or bits > 32:
        raise ValueError("bits")
    return (1 << bits) - 1


def mcm_up(src: int, src_bits: int, dst_bits: int) -> int:
    if src_bits <= 1 or dst_bits > 32 or src_bits >= dst_bits:
        raise ValueError("range")
    if src < 0 or src > max_value(src_bits):
        raise ValueError("src")
    scale_bits = dst_bits - src_bits
    src_center = 1 << (src_bits - 1)
    bit_shifted = src << scale_bits
    if src <= src_center:
        return bit_shifted
    repeat_bits = src_bits - 1
    repeat_mask = (1 << repeat_bits) - 1
    repeat_value = src & repeat_mask
    if scale_bits > repeat_bits:
        repeat_value <<= scale_bits - repeat_bits
    else:
        repeat_value >>= repeat_bits - scale_bits
    while repeat_value != 0:
        bit_shifted |= repeat_value
        repeat_value >>= repeat_bits
    return bit_shifted


def mcm_down(src: int, src_bits: int, dst_bits: int) -> int:
    if dst_bits <= 0 or dst_bits >= src_bits or src_bits > 32:
        raise ValueError("range")
    if src < 0 or src > max_value(src_bits):
        raise ValueError("src")
    return src >> (src_bits - dst_bits)


def ze_up(src: int, src_bits: int, dst_bits: int) -> int:
    if src_bits <= 0 or dst_bits > 32 or src_bits >= dst_bits:
        raise ValueError("range")
    if src < 0 or src > max_value(src_bits):
        raise ValueError("src")
    return src << (dst_bits - src_bits)


def ze_down_round(src: int, src_bits: int, dst_bits: int) -> int:
    if dst_bits <= 0 or dst_bits >= src_bits or src_bits > 32:
        raise ValueError("range")
    if src < 0 or src > max_value(src_bits):
        raise ValueError("src")
    scale_bits = src_bits - dst_bits
    half = 1 << (scale_bits - 1)
    shifted = (src + half) >> scale_bits
    mx = max_value(dst_bits)
    return mx if shifted > mx else shifted


def digest_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def first_divergence(a: bytes, b: bytes) -> int | None:
    if len(a) != len(b) or len(a) % 2:
        raise ValueError("length")
    for i in range(0, len(a), 2):
        if a[i : i + 2] != b[i : i + 2]:
            return i // 2
    return None


def dump_mcm7(path: str) -> None:
    out = bytearray()
    for _regime in range(128):
        for src in range(128):
            out += mcm_up(src, 7, 16).to_bytes(2, "little")
    with open(path, "wb") as f:
        f.write(out)


def dump_mcm16(path: str) -> None:
    out = bytearray()
    for _regime in range(128):
        for src in range(65536):
            out.append(mcm_down(src, 16, 7))
    with open(path, "wb") as f:
        f.write(out)


def dump_ze7(path: str) -> None:
    out = bytearray()
    for src in range(128):
        out += ze_up(src, 7, 16).to_bytes(2, "little")
    with open(path, "wb") as f:
        f.write(out)


def dump_ze16(path: str) -> None:
    out = bytearray(ze_down_round(src, 16, 7) for src in range(65536))
    with open(path, "wb") as f:
        f.write(out)


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("usage: oracle.py dump-mcm7|dump-mcm16|dump-ze7|dump-ze16|digest|diverge ...")
        return 2
    cmd = argv[1]
    if cmd == "dump-mcm7":
        dump_mcm7(argv[2])
    elif cmd == "dump-mcm16":
        dump_mcm16(argv[2])
    elif cmd == "dump-ze7":
        dump_ze7(argv[2])
    elif cmd == "dump-ze16":
        dump_ze16(argv[2])
    elif cmd == "digest":
        data = open(argv[2], "rb").read()
        print(digest_hex(data))
    elif cmd == "diverge":
        a = open(argv[2], "rb").read()
        b = open(argv[3], "rb").read()
        loc = first_divergence(a, b)
        print("none" if loc is None else loc)
    elif cmd == "table9":
        print(ze_up(127, 7, 16), 1019392)
    else:
        print("unknown command", cmd)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
