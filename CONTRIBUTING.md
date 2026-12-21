# Contributing

Use a synthetic input that demonstrates the change. Explain whether it affects the canonical grammar,
implementation, proof or reference comparison. Send security issues through [SECURITY.md](SECURITY.md).

Run the [quickstart](README.md#quickstart) on x86-64 Linux and give the build exit status and comparison count.
When changing a contract or proof, compare it to RFC 7468 and show a relevant incorrect implementation
that leaves a goal open. Preserve totality and the existing success, refusal and round-trip guarantees.
Keep proof checks enabled. A development target is for diagnosis only.

Document new third-party code and its license in [THIRD_PARTY.md](THIRD_PARTY.md).
Contributions are under GPL-3.0-only. There are no automated CI checks.
