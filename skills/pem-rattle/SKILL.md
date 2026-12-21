---
name: pem-rattle
description: Use or modify the Rattle parser and encoder for one canonical PEM block with a checked round trip.
---

Read README.md and SOUNDNESS.md before changing the implementation. Use the pinned Rattle revision on x86-64 Linux.
In this checkout depend on `//pem`. From a sibling Bazel module that imports `pem_rattle`, use `@pem_rattle//pem`.

Call `pem::encode(tag, contents)` on byte slices. Supply uppercase ASCII words with digits separated by single spaces
or hyphens and a nonempty payload. Call `pem::parse(wire)` to read one complete canonical block. Handle `None`
on either path. Read the label with `p.tag()` and opaque bytes with `p.contents()` or `p.into_contents()`.
No header fields, line ending normalization or surrounding material are supported.

Use synthetic bytes only. This is unaudited research. The parser establishes no trust in a payload or label.
Retain totality, the exact rejection contract and the round-trip law. Run the complete README quickstart and
inspect both the build status and comparison count.
