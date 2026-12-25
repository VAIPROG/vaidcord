# VaidCord DAVE dependency

This is the Rust crate from [Snazzah/davey at 1480b35](https://github.com/Snazzah/davey/tree/1480b35202922c5741f3e8530dacd417c545ad76/davey),
including its unit tests and MIT license. The source is unchanged. The manifest
uses a distinct crate name, repository and version for this distribution.

This snapshot of [upstream PR 35](https://github.com/Snazzah/davey/pull/35)
supports OpenMLS 0.10 and p256 0.14. Applications should depend on the
`voice` feature of `vaidcord`. The published package uses this dependency
under the alias `davey`.
