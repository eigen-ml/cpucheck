# cpucheck

cpucheck is a command line tool that helps to explain `Illegal instruction` crashes.
It reads an x86-64 ELF (Linux) or PE (Windows) file, finds which CPU features its instructions need, and compares them with a CPU.

## Why

I got `Illegal instruction` when an OpenBLAS build needed AVX, but my virtual CPU did not have it.
The error message did not say which instruction or which CPU feature was the problem, so I wrote a tool that shows this.

## Install

You need Rust 1.89 or newer.

```
cargo install --path .
```

Or build it and run `target/release/cpucheck`:

```
cargo build --release
```

## Usage

```
cpucheck FILE [--json] [--cpu-flags FILE] [--report out.html]
```

| Option | Meaning |
| --- | --- |
| `--json` | print JSON instead of a table |
| `--cpu-flags FILE` | compare with a saved `/proc/cpuinfo` or `lscpu` text |
| `--report FILE` | also write one HTML page |

| Exit code | Meaning |
| --- | --- |
| 0 | all needed features are present |
| 1 | something is missing |
| 2 | error |

Colours are off when the output is not a terminal, or when `NO_COLOR` is set.

### Check a program on this machine

Real output for `git.exe` from Git for Windows:

```
> cpucheck "C:/Program Files/Git/ucrt64/bin/git.exe"
File: C:/Program Files/Git/ucrt64/bin/git.exe
CPU:  this machine

FEATURE          INSTRUCTIONS  FIRST ADDRESS      PRESENT
SSE                     16039  0x140002618        yes
SSE2                    12439  0x140002602        yes
SSE3                       33  0x14000589f        yes
BMI1                        7  0x1400a6232        yes

All needed features are present.
```

The notes under the table are left out here.

### Check for another CPU

Save the CPU flags on the server:

```
cat /proc/cpuinfo > server.txt
```

Then check the program on your own computer:

```
cpucheck my-program --cpu-flags server.txt
```

The file `examples/vm-without-avx.txt` is a hand-written example of a virtual CPU without AVX.
Some lines of the real output for an `ffmpeg.exe` build (the table is shortened):

```
> cpucheck C:/ffmpeg/ffmpeg.exe --cpu-flags examples/vm-without-avx.txt
FEATURE          INSTRUCTIONS  FIRST ADDRESS      PRESENT
SSE2                  4890884  0x1400015e9        yes
SSE4.2                     28  0x144b1d3a0        yes
AVX                    694431  0x140481251        NO
AVX2                   651319  0x1404813d7        NO
AVX512F                518820  0x14060c85e        NO
```

ffmpeg chooses its code at run time, so this does not mean that it crashes on such a CPU.
It only means that the file contains these instructions.

## Tests

```
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The unit tests use hand-written instruction bytes (SSE2, AVX, AVX2, AVX-512), `cpuinfo` and `lscpu` text, the missing-feature logic, the HTML escaping and bad input files.

What was tested by hand, on Windows 11:

- PE files: cpucheck itself, `git.exe` and `ffmpeg.exe`.

What was not tested:

- No real Linux program was checked. ELF reading is only tested with a very small ELF file that the test creates itself.
- The tool was not built or run on Linux.
- The addresses and counts were not compared with another disassembler such as `objdump`.

## Limits

- A missing feature is a warning, not a proof of a crash. Libraries such as OpenBLAS can choose code at run time.
- Shared libraries (`.so`, `.dll`) that the program loads are not checked.
- The disassembly is linear: it reads one instruction after another. Data inside a code section can be read as instructions by mistake.
- `TZCNT` is counted as BMI1. An old CPU runs it as the older instruction `BSF` and does not crash, so a missing BMI1 may be harmless.
- Only the features in `src/cpu.rs` are checked.
- It does not check if the operating system has enabled AVX for a saved flag file; it only reads the flags.

## License

MIT
