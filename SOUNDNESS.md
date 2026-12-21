# What the build checks

The [library](pem/src/lib.rt) is total. Its public functions have no caller preconditions.
The [model](pem/specs/Lib.antt) represents slices by lists of natural numbers. The admissibility
predicate `Valid` requires a valid tag and a nonempty list of numbers below 256. The type `&[u8]`
already supplies the byte bound in actual calls.

## Model and scope

[RFC 7468 §2](https://www.rfc-editor.org/rfc/rfc7468#section-2) describes matching boundaries.
We match labels byte for byte, forbid headers and surrounding material, and choose a subset of the
[label grammar in §3](https://www.rfc-editor.org/rfc/rfc7468#section-3). Labels consist of nonempty uppercase
ASCII alphanumeric words separated by one space or hyphen. Each line ends in CRLF.
Figure 3 gives the body grammar. We emit full 64-character lines and one final nonempty line
of at most 64 characters. We include the closing line ending.

The [Base64 model](base64/specs/Lib.antt) uses the standard
[RFC 4648 §4 alphabet](https://www.rfc-editor.org/rfc/rfc4648#section-4) with padding and zero unused bits.

The first 11 bytes of the opening line precede the label. Five hyphens follow it. The opening line with CRLF
and the ending line with both adjacent CRLFs each occupy 18 bytes plus the label length. The final body break
therefore belongs to `end` in the model. A line of exactly 64 symbols has no extra blank line.

This mapping is a human reading of the standard. The Rust crate also supports inputs outside this profile.
No theorem compares the two implementations or formalizes the RFC prose. We use the Rust
[default encoder](https://docs.rs/crate/pem/4.0.1/source/src/lib.rs) for comparison only on shared inputs.

## Acceptance and rejection

`encode` specifies the exact option value for every label and byte slice. A successful `parse` certifies
`Valid` and exact equality between the input and the specified encoding of the two returned fields.
If it returns `None`, every admissible pair has a different encoding.

The reason this works is that candidate extraction need only recover fields on well-formed inputs.
The implementation takes the label before the first CR, estimates the body by length, and removes two
bytes out of every 66. Those skipped bytes might be anything. It reconstructs the entire block and
compares it to the original before accepting. This checks the exact positions and values of the skipped
bytes, both delimiters and the repeated label. The Base64 decoder then rules out malformed symbols,
padding or unused bits. A separate check rejects an empty payload.

## Why the original fields come back

1. [The loop invariants](pem/proofs/Invariants.antt) relate each processed prefix to the remainder.
   For the line length scan, the consumed byte count plus the remaining list length stays constant.
2. [The extraction lemmas](pem/proofs/Laws.antt) show that a valid tag has no CR, the inferred tag is exact,
   the two boundaries cancel, and stripping a wrapped text gives that same text.
3. [The uniqueness proof](pem/proofs/Unique.antt) works on padded four-symbol groups. Distinct six-bit
   values have distinct alphabet symbols. Padding identifies the length of the last group. Arithmetic
   recovers each original byte. Induction handles the remaining groups.
4. These results give injectivity of the complete frame. The `roundtrip` clause of `parse` says that
   for any admissible pair whose frame equals the input, parsing returns that very pair.
   The [example](example/src/main.rt) checks the composition of the executable functions.

## Trusted boundary

Only a successful normal build counts. The result relies on AnTT's checker, Rattle's translation and
machine model, the standard library contracts, compiler, cache, runtime and x86-64 Linux hardware.
An incorrect translation can give a proof about the wrong program. Memory or stack exhaustion can still
terminate execution. The proofs do not guarantee timing, resource limits, erasure, authenticity,
interpretation of the payload or production safety. The Rust reference, test driver, timing programs and
printing in the example are outside the functional proof.
