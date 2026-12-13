# Contributing guide

Thank you for investing your time in contributing to io-fs.

Whether you are a human or an AI agent, read these in order before touching the code:

1. the [Pimalaya README](https://github.com/pimalaya) for what the project is and how its repositories stack;
2. the [Pimalaya CONTRIBUTING](https://github.com/pimalaya/.github/blob/master/CONTRIBUTING.md) guide, which chains to the shared architecture and guidelines;
3. the inline header documentation, starting with src/lib.rs: it is the architecture document of this crate, and io-free's src/lib.rs the one of the core it plugs into;
4. the [cairn/](./cairn) folder for the development history and living plans (the Cairn convention: spec/, changes/, log/).

Everything below documents only what differs from the Pimalaya standards.

## Cairn

This repository follows [Cairn](https://github.com/pimalaya/cairn): a living spec, reviewable change proposals and a dated log, kept next to the code. Non-trivial work starts with a change folder under cairn/changes, and nothing behavioural is done until its delta is folded into cairn/spec and an entry is appended to cairn/log. The activation stanza is [AGENTS.md](./AGENTS.md).

Every io- crate touching files is written on these requests, and every fs host answers them: name the consumers a change moves in the proposal.

## No features

The crate has no cargo feature: it is no_std with alloc, and pulls no crate but io-free. There is a single build to check.

## Coverage

The suite aims at full line coverage, measured with tarpaulin from the devshell; .tarpaulin.toml keeps cairn/ out of the figure:

```sh
cargo tarpaulin --all-features --engine llvm --out Stdout
```
