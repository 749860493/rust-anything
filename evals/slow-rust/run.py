import argparse
import hashlib
import json
import os
import platform
import random
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
MISTAKES = ["clones", "println", "no_buffer", "list_search", "regex_in_loop"]
PAIRS = ["print", "digest", "hash", "nth", "queue", "search", "mix", "range"]


def write_log(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    dice = random.Random(7)
    with path.open("w") as log:
        for _ in range(lines):
            log.write(
                f"2026-12-{dice.randint(1, 31):02d} {dice.randint(0, 23):02d}:{dice.randint(0, 59):02d} "
                f"{dice.choice(['GET', 'GET', 'GET', 'POST'])} /{dice.choice(['cart', 'search', 'product', 'login'])} "
                f"user={dice.randint(1, 9999)} took {dice.randint(1, 1000)}ms\n"
            )


def build():
    for profile in ([], ["--release"]):
        subprocess.run(["cargo", "build", "--locked", "--quiet", *profile], cwd=HERE, check=True)
    about = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=HERE))
    return Path(about["target_directory"])


def once(command):
    start = time.perf_counter()
    child = subprocess.Popen(command, stdout=subprocess.PIPE)
    answer = hashlib.file_digest(child.stdout, "sha256").hexdigest()
    if child.wait():
        sys.exit(f"{command} ended with {child.returncode}")
    return answer, time.perf_counter() - start


def measure(title, commands, runs):
    first = {name: once(command) for name, command in commands.items()}
    if len({answer for answer, _ in first.values()}) > 1:
        sys.exit(f"{title}: the answers differ")
    first = {name: once(command)[1] for name, command in commands.items()}
    samples = {name: [] for name in commands}
    for run in range(runs):
        for name, command in commands.items():
            if run < 3 or first[name] < 3:
                samples[name].append(once(command)[1])
    found = {name: round(statistics.median(times), 4) for name, times in samples.items()}
    print(f"{title:15}" + "  ".join(f"{name} {seconds:.3f} s" for name, seconds in found.items()), flush=True)
    return found


def main():
    options = argparse.ArgumentParser(description="One program in Python and Rust, the same Rust with one mistake at a time, and eight small pairs.")
    options.add_argument("--runs", type=int, default=15)
    options.add_argument("--lines", type=int, default=500_000)
    options.add_argument("--save", type=Path)
    options = options.parse_args()

    log = HERE / "data" / f"requests-{options.lines}.txt"
    if not log.exists():
        write_log(log, options.lines)
    target = build()
    release, debug = target / "release", target / "debug"
    python = lambda name: [sys.executable, str(HERE / "python" / f"{name}.py")]
    versions = {"python": python("requests"), "rust": [str(release / "good")], "debug build": [str(debug / "good")]}
    versions |= {name.replace("_", " "): [str(release / name)] for name in MISTAKES}
    results = {
        "about": {
            "date": time.strftime("%Y-%m-%d"),
            "python": platform.python_version(),
            "rust": subprocess.check_output(["rustc", "--version"], text=True).strip(),
            "machine": f"{platform.system()} {platform.release()} {platform.machine()}, {os.cpu_count()} cores",
            "lines": options.lines,
            "runs": options.runs,
        },
        "one_program": measure("one program", {name: [*command, str(log)] for name, command in versions.items()}, options.runs),
        "pairs": {},
    }
    for name in PAIRS:
        versions = {"slow": [str(release / f"{name}_slow")], "fast": [str(release / f"{name}_fast")]}
        if (HERE / "python" / f"{name}.py").exists():
            versions = {"python": python(name), **versions}
        results["pairs"][name] = measure(name, versions, options.runs)
    if options.save:
        options.save.write_text(json.dumps(results, indent=1) + "\n")


if __name__ == "__main__":
    main()
