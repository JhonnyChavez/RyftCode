# RyftCode Windows patch

This source snapshot comes from the published Apache-2.0 `alacritty_terminal` 0.26.0 crate. The upstream revision recorded in `.cargo_vcs_info.json` is `94e7c8874e526b1e67b349d9ba30ddf81669119e`. The published crate SHA-256 is `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59`. `LICENSE-APACHE` contains the upstream license.

RyftCode modified `Cargo.toml` and `src/tty/windows/{blocking,child,conpty,mod}.rs`. The Windows changes use owned handles for startup, assign the shell to a Win32 job at creation, watch the owned process through polling and join both pipe workers after closing ConPTY. The backend uses the system ConPTY entry points. Alacritty's emulation, grid, VT parser and Unix backend come from the upstream snapshot.

The vendored package is excluded from the RyftCode workspace and omits the upstream reference-test corpus. RyftCode's integration tests exercise this dependency through the actual Windows backend.

The Windows input writer accepts an optional observer. It reports the byte count accepted by the input pipe and the count of ETX bytes in that successful write. It passes no byte slices or terminal content to RyftCode. This distinguishes buffering from writing to ConPTY. See [the fixture results and patched file hashes](../../docs/reports/G2-CTRL-C-STABILITY.md).
