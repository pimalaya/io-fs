---
cairn: log
change: bootstrap
landed: 2026-12-13
---

# Bootstrap

Carved out of io-free's fs module (io-free 6888fc1, master), whose history holds this code's past. io-free's change the-core-knows-no-request (rulings of 2026-12-13) leaves the core naming no request: each domain becomes a crate of its own, `io-<id>`, and each host one more, `io-<id>-<host>`. This is the filesystem domain. The repository held the io-socket era's io-fs (0.0.x on crates.io: copy, create, read, remove and rename coroutines with std, tokio and rayon runtimes), replaced whole on master; its history stays in git.

The requests, their parameters, replies and errors came over unchanged in behaviour. What changed is the shape around them:

- paths: `io_free::fs::*` became `io_fs::*`, `file`, `dir` and `path` staying modules;
- the `Io` methods became the extension trait `FsAsk`: io-free can no longer hold them as inherent methods; `FsYielding` names their futures;
- `FsFallible` gave way to io-free's `Fallible` (`type Error = FsError`): `Q::fail(err)` still builds a failed reply, and a host also fails a request with `Answer::fail`;
- `io_free::slot::Fs` became `FsSlot`;
- `fs_group!` answers io-free's group protocol, `(@embed $io, ...)`, and embeds as `Fs(group io_fs::fs_group)`.

io-free's tests/fs.rs came over with the requests, its clock now a request of the test's own (io-fs depends on no other domain), plus a failure answered through `Answer::fail`.

Capabilities recorded: requests, layers.
