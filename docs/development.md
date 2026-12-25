# Development

## Commands

| Task | Command |
|---|---|
| Check the types | `blood check` |
| Run all tests | `blood test` |
| Run the daemon from the source code | `blood run` |
| Build the daemon | `blood build --release bloodybgp.main -o bloodybgp` |
| Build `bldctl` | `blood build --release bldctl.main -o bldctl` |

## Source code

| Folder | Contents |
|---|---|
| `src/packet` | Encoders and decoders for BGP messages |
| `src/fsm` | The state machine of a peer |
| `src/kernel` | The messages of the Linux kernel (netlink) |
| `src/table` | Route tables, best route selection, and policies |
| `src/daemon` | TCP connections, timers, and the common state |
| `src/api` | The HTTP API |
| `src/cli` | The `bldctl` command |
| `src/config` | The configuration file and the reload function |
| `src/rpki` | ROAs and the RTR protocol |
| `src/bmp` | The BMP protocol |
| `src/metrics` | Prometheus metrics |
| `src/grpc` | The gRPC API |
| `src/tests` | Tests |
| `src/bench` | The benchmark programs of BloodyBGP |
| `docs/benchmarks` | [Benchmarks](https://github.com/VahidTa/bloodybgp/blob/main/docs/benchmarks/README.md): the programs for RustyBGP and GoBGP |
| `tools/bldctl` | The start function of `bldctl` |

## Design

One task controls all BGP connections. It does not wait for a slow peer, because each peer has its own send buffer. A large table goes to a peer in parts. If the buffer of a peer becomes full, the daemon resets that session.

The state machine and the route tables do not use the network. Thus, tests can examine them without sockets.

## Rules for a change

1. Write all code in Blood. Files in a different language are permitted only in `docs`.
2. Obey the applicable RFC. If the RFC permits more than one solution, use the behavior of GoBGP and RustyBGP.
3. Write a test that fails before the change.
4. Run `blood check` and `blood test`.
5. If the change is in the codec, the route tables, or the policies, run the benchmarks before and after it.
6. Update this documentation if the behavior changes.

## Build this documentation

1. Install [mdBook](https://rust-lang.github.io/mdBook/).
2. Start a local server:

   ```sh
   mdbook serve
   ```

3. Open `http://localhost:3000` in a browser.
