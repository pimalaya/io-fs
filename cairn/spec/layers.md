---
cairn: spec
capability: layers
status: current
---

# Layers

Every filesystem request passes one level down (`io_free::forward::Forward`), so a layer answering some requests as a coroutine forwards the rest.

### Requirement: Every filesystem request forwards

Each filesystem request SHALL implement `Forward`, its reply going up as is: every reply owns its data. The group's sum SHALL therefore forward from any vocabulary embedding the group, through the `forward` method `io_free::vocab!` generates.

#### Scenario: A layer over a filesystem coroutine
- GIVEN a layer answering the clock itself and forwarding the filesystem group below
- WHEN its inner coroutine asks every filesystem request then the clock
- THEN each request reaches the host below with what it asked, and each reply the inner coroutine as the host gave it

#### Scenario: A replaced path through a layer
- GIVEN a layer forwarding the filesystem group below
- WHEN the host below answers a range write `FsError::Replaced`
- THEN the inner coroutine gets `FsError::Replaced`, told from any other failure by its variant alone
