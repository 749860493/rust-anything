import argparse
import hashlib
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROGRAMS = {
    "planets": ["1000000"],
    "typos": ["words.txt", "typos.txt"],
    "route": ["grid.txt"],
    "top": ["sales.csv"],
    "orders": ["orders.jsonl"],
    "sales": ["sales.csv"],
    "words": ["text.txt"],
    "sort": ["names.txt"],
    "logs": ["access.log"],
    "checksum": ["backup.bin"],
    "hello": [],
    "typos_threads": ["words.txt", "typos.txt"],
    "typos_processes": ["words.txt", "typos.txt"],
}
SHARED = {"typos_processes": "typos_threads"}


def once(command):
    start = time.perf_counter()
    child = subprocess.Popen(command, stdout=subprocess.PIPE)
    answer = hashlib.file_digest(child.stdout, "sha256").hexdigest()
    _, status, used = os.wait4(child.pid, 0)
    seconds = time.perf_counter() - start
    child.returncode = os.waitstatus_to_exitcode(status)
    if child.returncode:
        sys.exit(f"{command[0]} {command[1:]} ended with {child.returncode}")
    memory = used.ru_maxrss if platform.system() == "Darwin" else used.ru_maxrss * 1024
    return answer, {"seconds": seconds, "cpu": used.ru_utime + used.ru_stime, "memory": memory}


def middle(runs):
    return {name: round(statistics.median(run[name] for run in runs), 4) for name in runs[0]}


def lines(path):
    return sum(bool(line.strip()) for line in path.read_text().splitlines())


def main():
    options = argparse.ArgumentParser(description="The same programs in Python and Rust: same answers, then speed and memory.")
    options.add_argument("--python", default=sys.executable)
    options.add_argument("--data", type=Path, default=HERE / "data")
    options.add_argument("--runs", type=int, default=15)
    options.add_argument("--only", type=lambda text: text.split(","), default=list(PROGRAMS))
    options.add_argument("--save", type=Path)
    options = options.parse_args()

    if not (options.data / "backup.bin").exists():
        subprocess.run([sys.executable, HERE / "data.py", options.data], check=True)
    subprocess.run(["cargo", "build", "--release", "--locked", "--quiet"], cwd=HERE / "rust", check=True)
    about = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=HERE / "rust"))
    built = Path(about["target_directory"]) / "release"

    commands, samples = {}, {}
    for name in options.only:
        inputs = [value if value.isdigit() else str(options.data / value) for value in PROGRAMS[name]]
        python = [options.python, str(HERE / "python" / f"{name}.py"), *inputs]
        rust = [str(built / SHARED.get(name, name)), *inputs]
        if once(python)[0] != once(rust)[0]:
            sys.exit(f"{name}: the answers differ")
        commands[name] = (python, rust)
        samples[name] = ([], [])
    print(f"{len(commands)} programs, the same answers in both languages")

    for _ in range(options.runs):
        for name, pair in commands.items():
            for command, found in zip(pair, samples[name]):
                found.append(once(command)[1])

    rows = {}
    print(f"{'':16}{'Python':>10}{'Rust':>10}{'faster':>9}{'Python':>12}{'Rust':>10}")
    for name, (python, rust) in samples.items():
        a, b = middle(python), middle(rust)
        rows[name] = {"python": a, "rust": b}
        print(
            f"{name:16}{a['seconds']:>9.3f}s{b['seconds']:>9.3f}s{a['seconds'] / b['seconds']:>8.1f}x"
            f"{a['memory'] / 1e6:>9.1f} MB{b['memory'] / 1e6:>7.1f} MB"
        )
    single = [name for name in rows if name not in ("typos_threads", "typos_processes")]
    size = {
        "python": sum(lines(HERE / "python" / f"{name}.py") for name in single),
        "rust": sum(lines(HERE / "rust" / "src" / "bin" / f"{name}.rs") for name in single) + lines(HERE / "rust" / "src" / "lib.rs"),
    }
    print(f"lines without blank ones: Python {size['python']}, Rust {size['rust']}")
    if options.save:
        version = lambda *command: subprocess.check_output(command, text=True).strip()
        about = {
            "date": time.strftime("%Y-%m-%d"),
            "python": version(options.python, "--version"),
            "rust": version("rustc", "--version"),
            "machine": f"{platform.system()} {platform.release()} {platform.machine()}, {os.cpu_count()} cores",
            "runs": options.runs,
            "lines": size,
        }
        options.save.parent.mkdir(parents=True, exist_ok=True)
        options.save.write_text(json.dumps({"about": about, "programs": rows}, indent=1) + "\n")


if __name__ == "__main__":
    main()
