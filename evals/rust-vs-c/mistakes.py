import argparse
import os
import re
import signal
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent / "mistakes"
WARN = ["-Wall", "-Wextra"]
WAYS = {
    "C": ("c", [os.environ.get("CC", "cc"), "-std=c17", "-O2", *WARN]),
    "C with sanitizers": ("c", [os.environ.get("CC", "cc"), "-std=c17", "-O1", "-g", "-fsanitize=address,undefined", *WARN]),
    "C++": ("cpp", [os.environ.get("CXX", "c++"), "-std=c++20", "-O2", *WARN]),
    "Rust": ("rust", ["rustc", "--edition=2024", "-O"]),
    "Rust, debug build": ("rust", ["rustc", "--edition=2024"]),
}
ENDING = {"c": "c", "cpp": "cpp", "rust": "rs"}


def look(way, name, folder):
    language, compiler = WAYS[way]
    if "sanitizers" in way and name == "two_threads":
        compiler = [part.replace("address,undefined", "thread") for part in compiler]
    program = Path(folder) / f"{way} {name}"
    source = HERE / language / f"{name}.{ENDING[language]}"
    built = subprocess.run([*compiler, "-o", program, source], capture_output=True, text=True)
    if built.returncode:
        code = re.search(r"error(\[E\d+\])?: (.*)", built.stderr)
        return "doesn't compile", code[0] if code else built.stderr.strip()
    warned = re.findall(r"warning: (.*)", built.stderr)
    said = f"warns ({warned[0]})" if warned else "no warning"
    ran = subprocess.run([program], capture_output=True, timeout=60)
    out = ran.stdout.decode("utf-8", "replace").strip()
    error = [line for line in ran.stderr.decode("utf-8", "replace").splitlines() if line.strip()]
    if "sanitizers" in way:
        found = [line for line in error if re.search(r"ERROR: |WARNING: |runtime error", line)]
        return said, "found: " + re.sub(r"==\d+==|/\S+/", "", found[0]) if found else f"prints {out!r}, nothing found"
    if ran.returncode < 0:
        return said, f"stopped by {signal.Signals(-ran.returncode).name} after {out!r}, message {error[:1]}"
    if ran.returncode:
        return said, f"stops: {' '.join(error[1:2]) or ran.returncode}"
    return said, f"prints {out!r}"


def main():
    options = argparse.ArgumentParser(description="Twelve classic mistakes: what the compiler says and what the program does.")
    options.add_argument("--only", type=lambda text: text.split(","), default=sorted(path.stem for path in (HERE / "c").glob("*.c")))
    options = options.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        for name in options.only:
            print(name)
            for way in WAYS:
                print(f"  {way:18} {': '.join(look(way, name, folder))}")


if __name__ == "__main__":
    main()
