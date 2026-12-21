# Sources and licenses

* [pem 4.0.1](https://github.com/jcreekmore/pem-rs/tree/f3bcf613b6a923b952f9f70885826ad97716109a)
  by Jonathan Creekmore and contributors is the Rust reference. Its [MIT license](licenses/pem/LICENSE.md)
  is included. Cargo fetches it for tests and benchmarks. The Rattle implementation has no Rust dependency.
* [base64-rattle](https://github.com/jiayaoqijia/base64-rattle/tree/8fe38d3e48001ee482b96c6ea157f1fe6d37cc20/base64)
  by the base64-rattle Authors supplies the entire [base64](base64) directory, unchanged under
  [GPL-3.0-only](LICENSE). This includes its specifications, proofs and build definition.
  The proof of payload uniqueness in this port uses the same group arithmetic.
* [RFC 7468, sections 2 and 3](https://www.rfc-editor.org/rfc/rfc7468#section-3)
  describes the textual envelope. [RFC 4648, section 4](https://www.rfc-editor.org/rfc/rfc4648#section-4)
  defines the standard Base64 alphabet. Neither document is bundled.
* [Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  and its libraries are external build dependencies. The module expects a sibling checkout.
