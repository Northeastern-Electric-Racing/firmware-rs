#!/usr/bin/env python3
"""Decode a crash report CAN frame sent by the crash-handler crate.

The frame is 8 bytes, packed big-endian by cangen:
    kind (u8) | count (u8) | line (u16) | detail (u32)

- Panic (kind 2): `detail` is an FNV-1a hash of the source file path rustc gave the panic.
  For a workspace project that path is relative to the workspace root, e.g.
  "shepherd-3/src/can.rs", so the script hashes every <project>/src/**/*.rs path the same way.
- HardFault (kind 1): `detail` is the PC. Looking it up needs the exact ELF that was running.
- defmt panic (kind 3): no location is recorded.

Examples:
    decode_crash.py 02 01 00 2a 1c 3e 5f 7a --repo ../h5-projects-rs --project shepherd-3
    decode_crash.py 0201002a1c3e5f7a --repo ../h5-projects-rs
    decode_crash.py 01 01 00 00 08 01 23 45 --elf path/to/shepherd-3.elf
    decode_crash.py --fields 2 1 42 0x1c3e5f7a --repo ../h5-projects-rs
"""

import argparse
import glob
import os
import shutil
import subprocess
import sys
from pathlib import Path

KINDS = {1: "HardFault", 2: "panic", 3: "defmt panic"}
HARDFAULT, PANIC, DEFMT_PANIC = 1, 2, 3


def fnv1a(data: bytes) -> int:
    """Same hash as `fnv1a` in crash-handler's lib.rs."""
    h = 0x811C9DC5
    for b in data:
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return h


def parse_frame(parts):
    hex_str = "".join(parts).replace("0x", "").replace(":", "").replace(",", "")
    try:
        data = bytes.fromhex(hex_str)
    except ValueError:
        sys.exit(f"error: not hex bytes: {' '.join(parts)}")
    if len(data) != 8:
        sys.exit(f"error: expected 8 data bytes, got {len(data)}")
    kind, count = data[0], data[1]
    line = int.from_bytes(data[2:4], "big")
    detail = int.from_bytes(data[4:8], "big")
    return kind, count, line, detail


def find_projects(repo: Path, project):
    if project:
        if not (repo / project / "src").is_dir():
            sys.exit(f"error: {repo / project / 'src'} doesn't exist")
        return [project]
    return sorted(p.name for p in repo.iterdir() if (p / "src").is_dir() and (p / "Cargo.toml").is_file())


def match_file(file_hash, repo, project, extra_dirs):
    """Returns every source path whose hash matches."""
    matches = []
    if repo:
        repo = Path(repo).resolve()
        for name in find_projects(repo, project):
            for path in (repo / name / "src").rglob("*.rs"):
                rel = path.relative_to(repo).as_posix()
                if fnv1a(rel.encode()) == file_hash:
                    matches.append(rel)
    for extra in extra_dirs:
        for path in Path(extra).resolve().rglob("*.rs"):
            if fnv1a(str(path).encode()) == file_hash:
                matches.append(str(path))
    return matches


ADDR2LINE_HINT = "For the full inlined call chain, install addr2line: cargo install addr2line --features bin"


def find_tool(names):
    """First of `names` found in the Rust toolchain's llvm-tools, then on PATH."""
    try:
        sysroot = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, check=True).stdout.strip()
        for name in names:
            found = glob.glob(os.path.join(sysroot, "lib", "rustlib", "*", "bin", name))
            if found:
                return found[0]
    except (OSError, subprocess.CalledProcessError):
        pass
    for name in names:
        if shutil.which(name):
            return name
    return None


def addr2line(pc, elf):
    """The inlined call chain at `pc`, innermost frame first, or None if no addr2line worked."""
    tool = find_tool(["addr2line", "llvm-addr2line", "arm-none-eabi-addr2line"])
    if not tool:
        return None
    result = subprocess.run([tool, "-f", "-C", "-i", "-e", elf, hex(pc)], capture_output=True, text=True)
    lines = result.stdout.strip().splitlines()
    if result.returncode != 0 or not lines or lines[-1].startswith("??"):
        return None
    # pairs of (function, file:line)
    return "\n".join(f"  {fn}\n      at {loc}" for fn, loc in zip(lines[0::2], lines[1::2]))


def objdump(pc, elf):
    """The function containing `pc` and the innermost source line, using llvm-objdump from the
    llvm-tools rustup component (the firmware-rs and h5-projects-rs toolchain files install it)."""
    tool = find_tool(["llvm-objdump", "arm-none-eabi-objdump"])
    if not tool:
        return None
    args = ["-d", "-l", "-C", f"--start-address={hex(pc)}", f"--stop-address={hex(pc + 2)}", elf]
    result = subprocess.run([tool, *args], capture_output=True, text=True)
    function = location = None
    for line in result.stdout.splitlines():
        if line.endswith(">:") and "<" in line:
            function = line[line.index("<") + 1 : -2]
        elif line.startswith("; ") and not line.endswith("():"):
            location = line[2:]
    if result.returncode != 0 or not function:
        return f"  0x{pc:08x} isn't in this ELF's code. Is it the exact build that was running?"
    return f"  in {function}\n      at {location or '(no line info)'}\n{ADDR2LINE_HINT}"


def lookup_pc(pc, elf):
    found = addr2line(pc, elf) or objdump(pc, elf)
    return found or f"Couldn't look up the PC: no addr2line or llvm-objdump found. {ADDR2LINE_HINT}"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("data", nargs="*", help="the 8 data bytes of the crash report frame, in hex")
    parser.add_argument("--fields", nargs=4, metavar=("KIND", "COUNT", "LINE", "DETAIL"),
                        help="already-decoded fields instead of raw bytes (decimal or 0x hex)")
    parser.add_argument("--repo", help="path to h5-projects-rs (or another workspace), to look up a panic's file")
    parser.add_argument("--project", help="only search this project, e.g. shepherd-3 (default: every project in --repo)")
    parser.add_argument("--extra-dir", action="append", default=[],
                        help="also hash the absolute paths of every .rs file under this folder (for panics inside "
                             "dependencies, only works on the machine that built the firmware)")
    parser.add_argument("--elf", help="the exact ELF that was running, to look up a HardFault's PC")
    args = parser.parse_args()

    if args.fields:
        if args.data:
            parser.error("give either raw bytes or --fields, not both")
        kind, count, line, detail = (int(x, 0) for x in args.fields)
    elif args.data:
        kind, count, line, detail = parse_frame(args.data)
    else:
        parser.error("give the frame's data bytes or --fields")

    print(f"kind:   {kind} ({KINDS.get(kind, 'unknown')})")
    print(f"count:  {count} crash(es) since the board last ran 10 s without crashing")
    print(f"line:   {line}")
    print(f"detail: 0x{detail:08x}")

    if kind == PANIC:
        if not args.repo and not args.extra_dir:
            print("\nPass --repo (and optionally --project) to look up the panic's file.")
            return
        matches = match_file(detail, args.repo, args.project, args.extra_dir)
        if not matches:
            print("\nNo source file matched. The panic may be inside a dependency (see --extra-dir), or the "
                  "file was renamed or moved since that build.")
        for path in matches:
            print(f"\npanicked at {path}:{line}")
    elif kind == HARDFAULT:
        print(f"\nHardFault at PC 0x{detail:08x}")
        if args.elf:
            print(lookup_pc(detail, args.elf))
        else:
            print("Pass --elf <the exact ELF that was running> to look up the source line.")
    elif kind == DEFMT_PANIC:
        print("\ndefmt panic: no location is recorded. With a probe attached, the defmt log has it.")


if __name__ == "__main__":
    main()
