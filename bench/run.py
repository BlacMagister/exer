"""Compare process wall times with compilation excluded."""
from pathlib import Path
from statistics import median
from subprocess import check_output, check_call
from tempfile import TemporaryDirectory
from time import perf_counter_ns
import os

os.chdir(Path(__file__).resolve().parents[1])
with TemporaryDirectory() as folder:
    tmp = Path(folder)
    generated = tmp / "exer.rs"
    generated.write_bytes(check_output(["cargo", "run", "-q", "--locked", "--",
                                       "emit", "bench/list.exer"]))
    bins = {}
    for name, src in [("Exer", generated), ("Rust", "bench/list.rs")]:
        bins[name] = tmp / (name + (".exe" if os.name == "nt" else ""))
        check_call(["rustc", "--edition=2021", "-O", "-C", "overflow-checks=yes",
                    src, "-o", bins[name]])
    samples = {name: [] for name in bins}
    expected = str(sum(i % 97 for i in range(1_000_000))).encode()
    for i in range(24):
        for name in (reversed(bins) if i % 2 else bins):
            start = perf_counter_ns()
            result = check_output([bins[name]])
            elapsed = (perf_counter_ns() - start) / 1e6
            if result.strip() != expected:
                raise ValueError((name, result))
            if i >= 4:
                samples[name].append(elapsed)
    print("Checksum", expected.decode())
    for name, times in samples.items():
        print(f"{name} median {median(times):.3f} ms")
