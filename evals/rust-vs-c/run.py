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
PYTHON_PAGE = HERE.parent / "rust-vs-python"
PROGRAMS = {
    "planets": ["10000000"],
    "typos": ["words.txt", "typos.txt"],
    "route": ["grid.txt"],
    "top": ["sales.csv"],
    "sales": ["sales.csv"],
    "words": ["text.txt"],
    "sort": ["names.txt"],
    "logs": ["access.log"],
    "hello": [],
}
LANGUAGES = ["c", "cpp", "rust"]
FLAGS = ["-O3", "-ffp-contract=off", "-Wall", "-Wextra"]


def build(names):
    compilers = {"c": [os.environ.get("CC", "cc"), "-std=c17"], "cpp": [os.environ.get("CXX", "c++"), "-std=c++20"]}
    built = {}
    for language, compiler in compilers.items():
        folder = HERE / "build" / language
        folder.mkdir(parents=True, exist_ok=True)
        for name in names:
            subprocess.run([*compiler, *FLAGS, "-o", folder / name, HERE / language / f"{name}.{language}", "-lm", "-lpthread"], check=True)
        built[language] = folder
    subprocess.run(["cargo", "build", "--release", "--locked", "--quiet"], cwd=HERE / "rust", check=True)
    about = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=HERE / "rust"))
    built["rust"] = Path(about["target_directory"]) / "release"
    return built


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


def lines(paths):
    return sum(bool(line.strip()) for path in paths for line in path.read_text().splitlines())


def main():
    options = argparse.ArgumentParser(description="The same programs in C, C++ and Rust: same answers, then speed and memory.")
    options.add_argument("--data", type=Path, default=PYTHON_PAGE / "data")
    options.add_argument("--runs", type=int, default=15)
    options.add_argument("--only", type=lambda text: text.split(","), default=list(PROGRAMS))
    options.add_argument("--save", type=Path)
    options = options.parse_args()

    if not (options.data / "backup.bin").exists():
        subprocess.run([sys.executable, PYTHON_PAGE / "data.py", options.data], check=True)
    built = build(options.only)

    commands, samples = {}, {}
    for name in options.only:
        inputs = [value if value.isdigit() else str(options.data / value) for value in PROGRAMS[name]]
        commands[name] = {language: [str(built[language] / name), *inputs] for language in LANGUAGES}
        answers = {once(command)[0] for command in commands[name].values()}
        if len(answers) > 1:
            sys.exit(f"{name}: the answers differ")
        samples[name] = {language: [] for language in LANGUAGES}
    print(f"{len(commands)} programs, the same answers in all three languages")

    for _ in range(options.runs):
        for name, versions in commands.items():
            for language, command in versions.items():
                samples[name][language].append(once(command)[1])

    print(f"{'':14}" + "".join(f"{language:>10}" for language in LANGUAGES) + "   " + "".join(f"{language:>12}" for language in LANGUAGES))
    rows = {}
    for name, found in samples.items():
        rows[name] = {language: middle(runs) for language, runs in found.items()}
        print(
            f"{name:14}"
            + "".join(f"{row['seconds']:>9.3f}s" for row in rows[name].values())
            + "   "
            + "".join(f"{row['memory'] / 1e6:>9.1f} MB" for row in rows[name].values())
        )
    counted = [name for name in rows if name != "hello"]
    size = {
        "c": lines([HERE / "c" / f"{name}.c" for name in counted] + [HERE / "c" / "common.h", HERE / "c" / "table.h"]),
        "cpp": lines([HERE / "cpp" / f"{name}.cpp" for name in counted] + [HERE / "cpp" / "files.hpp"]),
        "rust": lines([HERE / "rust" / "src" / "bin" / f"{name}.rs" for name in counted]),
    }
    print("lines without blank ones: " + ", ".join(f"{language} {count}" for language, count in size.items()))
    if options.save:
        version = lambda *command: subprocess.check_output(command, text=True).splitlines()[0]
        about = {
            "date": time.strftime("%Y-%m-%d"),
            "c": version(os.environ.get("CC", "cc"), "--version"),
            "rust": version("rustc", "--version"),
            "flags": FLAGS,
            "machine": f"{platform.system()} {platform.release()} {platform.machine()}, {os.cpu_count()} cores",
            "runs": options.runs,
            "lines": size,
        }
        options.save.parent.mkdir(parents=True, exist_ok=True)
        options.save.write_text(json.dumps({"about": about, "programs": rows}, indent=1) + "\n")


if __name__ == "__main__":
    main()
