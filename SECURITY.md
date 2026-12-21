# Security

This is unaudited research on byte framing. Keep it out of production. Use only synthetic input.

* Limit input size and available resources before calling the library. A parse can allocate a label,
  a candidate body, a reconstructed block and the decoded bytes. Allocation failure can stop the process.
* Expect input-dependent timing and ordinary heap storage. Intermediate copies are not erased.
* Treat the label and payload as untrusted after success. Parsing does not establish origin, validity
  of the contents or permission to act on them.
* The recognized grammar is deliberately narrow. Do not silently retry rejected input with a more permissive parser.

Report a security problem through
[private vulnerability reporting](https://github.com/jiayaoqijia/pem-rattle/security/advisories/new).
Include revisions, platform, command and a synthetic reproducer. Omit confidential data from every report.
There is no supported release or response-time commitment. See [SOUNDNESS.md](SOUNDNESS.md).
