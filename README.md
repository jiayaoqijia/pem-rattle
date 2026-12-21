<p align="center"><img src="docs/logo.svg" width="112" alt="Wrapped text with matching boundaries" /></p>
<h1 align="center">pem-rattle</h1>
<p align="center"><strong>One canonical PEM block with a machine-checked round trip</strong><br />
A subset of <a href="https://docs.rs/pem/4.0.1/pem/">pem 4.0.1</a> in
<a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/Rust%20comparisons-4152-255da3" alt="4,152 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#scope">Scope</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

For the three bytes `ABC` under the label `DEMO 1`, the encoder writes three lines, each ending in CRLF.

```text
-----BEGIN DEMO 1-----
QUJD
-----END DEMO 1-----
```

The [example](example/src/main.rt) checks that the label and contents survive encoding and parsing.

```rust
let p = roundtrip(b"DEMO 1", b"ABC").unwrap();
assert!(p.tag() == b"DEMO 1");
assert!(p.contents() == b"ABC");
```

| Evidence | Scope |
|:--|:--|
| Proved | Exact encoded bytes, acceptance and refusal for the model, and recovery of both fields |
| Tested | 4,152 comparisons with Rust plus malformed blocks and truncations |
| No claim | General Rust equivalence, permissive parsing, payload validity or authenticity |

## Features

* Encode opaque bytes with standard padded Base64 and a line break every 64 characters.
* Read one complete block, infer its label, and check the matching closing line.
* Borrow either field or move the decoded bytes out of the result.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
With that revision already built, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/pem-rattle.git
cd pem-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/pem.tsv)
bazel run //tests/vector_test -- "$PWD/tests/vectors/pem.tsv"
```

Check for a zero exit from the build, the three lines above and `vector_test: 4152 passed, 0 failed`.

## Scope

This is a restricted profile of [RFC 7468 §3, figure 3](https://www.rfc-editor.org/rfc/rfc7468#section-3).
The label has one or more words of uppercase ASCII letters and digits. Each separator is one space or hyphen.
The label must match exactly at both ends. Every line ends in CRLF, including the closing boundary.
The payload is nonempty. Each Base64 line has 64 characters except the last, which has 4 to 64.
The parser rejects leading or trailing material.

## Formal verification

The [model](pem/specs/Lib.antt) specifies the bytes of a complete frame. Three contracts on
[`parse`](pem/src/lib.rt) connect the executable parser to this definition.

```mermaid
flowchart LR
  pair["Valid label and bytes"] --> encode["Encode"]
  encode --> wire["Canonical block"]
  wire --> parse["Parse"]
  parse --> back["Recovered fields"]
  pair --> eq{"Same label and bytes"}
  back --> eq
  style eq fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

### What is proved

* **Acceptance.** Every successful parse returns an admissible pair whose specified encoding is the entire input.
* **Refusal.** If parsing fails, no admissible pair encodes to the input.
* **Round trip.** For every admissible pair, parsing its encoding returns exactly that label and payload.
  The [example caller](example/src/main.rt) proves this using both public functions.

The [extraction lemmas](pem/proofs/Laws.antt) recover the label and the Base64 text.
The [group proof](pem/proofs/Unique.antt) shows that two different byte lists cannot share that text.
The public entry points are total and have no caller preconditions.

### What the proofs rest on

AnTT checks the Rattle translation against the contracts. This relies on the model, translator, standard library,
compiler, build system and x86-64 Linux execution model. Resource exhaustion can still end the program.
[SOUNDNESS.md](SOUNDNESS.md) maps the model to the standard and explains the limits.

### What it took

The [pem](pem) directory has 121 implementation lines, 29 contract lines, 38 model lines and 140 proof lines.
These counts exclude comments, blank lines, the vendored Base64 package and client programs.

## Design

The parser can skip two bytes at each expected line break because it later checks the whole block.
If someone puts spaces where CRLF belongs, reconstruction writes CRLF and the comparison fails.

```mermaid
flowchart TD
  input["Input bytes"] --> tag["Infer and validate label"]
  tag --> body["Slice body and remove line breaks by position"]
  body --> build["Rebuild using the candidate text"]
  input --> same{"Equal byte for byte?"}
  build --> same
  same -->|Yes| decode["Decode standard padded Base64"]
  same -->|No| reject["Reject"]
  decode -->|Nonempty bytes| ok["Return label and payload"]
  decode -->|Empty or malformed| reject
  tag -->|Invalid| reject
```

## API

| Call | Result |
|:--|:--|
| `pem::valid_label(tag)` | Whether the byte slice is an admissible label |
| `pem::encode(tag, contents)` | `Option<Vec<u8>>` with the complete frame |
| `pem::parse(wire)` | `Option<Pem>` with the label and decoded bytes |
| `p.tag()`, `p.contents()` | Borrowed byte slices |
| `p.into_contents()` | Owned payload, consuming the block |

## What is missing

The Rust crate also handles headers, multiple blocks, configurable line endings and wrapping.
This port omits these, detailed errors, streaming and Serde. Some standard labels and line endings are outside
the chosen profile. The parser treats all payloads as opaque bytes.

## AI skill

[SKILL.md](skills/pem-rattle/SKILL.md) describes the API, supported profile and checks.
Plugin metadata is in [.claude-plugin](.claude-plugin).

## Layout

| Directory | Contents |
|:--|:--|
| [pem/src](pem/src) | Library and public contracts |
| [pem/specs](pem/specs) and [pem/proofs](pem/proofs) | Model, invariants and proofs |
| [base64](base64) | Vendored verified codec with its proofs |
| [example](example) | Checked round-trip caller |
| [tests](tests) and [bench](bench) | Reference generator, comparisons and timing drivers |

## Tests

The [generator](tests/oracle/src/main.rs) asks Rust pem 4.0.1 to encode and parse eight synthetic labels
at 519 lengths each. Sizes cover 1–512 bytes, both sides of 1,024 and 4,096, those exact lengths, and 65,536.
The [comparison driver](tests/vector_test/src/main.rs) checks the entire encoding and both decoded fields.
It separately checks invalid labels, missing padding, nonzero unused bits, blank bodies, extra text and
mismatched boundaries. It truncates a multiline sample at every position and replaces each byte in turn
with 255. These negative tests are outside the 4,152 comparison count.

### Planted bugs

The build refused all nine changes below. We applied one at a time. The ordinary `bazel build //pem` left a return
contract open in each case. The unchanged source builds successfully.

| Change | Failed contract |
|:--|:--|
| Remove a hyphen from the opening marker | Exact opening bytes |
| Insert an extra space after END | Exact closing bytes |
| Reverse the encoder's empty-payload test | Exact encoding result |
| Encode with the URL-safe Base64 alphabet | Exact encoding result |
| Decode with padding disabled | Acceptance, refusal and round trip |
| Reject nonempty decoded payloads and let empty ones through | Acceptance, refusal and round trip |
| Reject frames that match the rebuilt bytes | Acceptance, refusal and round trip |
| Return the payload from `tag()` | Label accessor |
| Take one extra byte for the inferred label | Exact candidate label |

## Benchmarks

Best of nine batches on a shared x86-64 Linux VM with an Intel Xeon at 2.20 GHz.
Each cell gives nanoseconds per **encode / parse**. Inputs are synthetic. The Rust encoder receives
an already constructed `Pem`. Rattle receives two slices and also validates the label.

| Payload bytes | Rattle O3 | Rust 1.97.1 LTO | Rust LTO + AVX2 |
|--:|--:|--:|--:|
| 48 | 447 / 797 | 438 / 873 | 435 / 958 |
| 1,024 | 2,858 / 6,216 | 2,324 / 12,317 | 2,315 / 13,919 |
| 65,536 | 154,790 / 347,243 | 121,288 / 736,530 | 121,919 / 840,277 |

Rattle encoded more slowly and parsed faster at each measured size. The parsers recognize different languages.
These timings describe these runs only. The batches use 20,000, 2,000 and 40 iterations respectively.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Does the parser accept LF-only blocks?** No. The encoder writes CRLF throughout and parsing requires that form.

**What does a successful parse tell me about the contents?** It gives the exact bytes encoded under the label.
The program makes no decision about their meaning or origin.

## Security

Use synthetic inputs only. Read [SECURITY.md](SECURITY.md) before reporting a problem.

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md). The library is [GPL-3.0-only](LICENSE).
Thanks to the authors of pem, base64-rattle and Rattle. [THIRD_PARTY.md](THIRD_PARTY.md) records the sources.
