# Polkadot SDK Parachain: From Zero to a Running Local Network

A hands-on learning project built on the official [Polkadot SDK Parachain Template](https://github.com/paritytech/polkadot-sdk-parachain-template). It customizes a FRAME pallet, registers it in a runtime, compiles the node, and launches a local Relay Chain plus parachain with [Zombienet](https://github.com/paritytech/zombienet).

This is the foundation for **OmniLend**, a planned application-specific lending parachain.

> **Scope:** Everything here runs on a local development network. Nothing is deployed to Polkadot or any public network, and this code has not been audited.

## What this project demonstrates

- Setting up a Polkadot SDK environment on Windows using WSL2 and Ubuntu
- Modifying a FRAME pallet with custom validation (`ZeroNotAllowed`)
- Unit testing a pallet with a mock runtime
- Registering a pallet in the runtime and implementing its `Config`
- Compiling the runtime (Wasm) and the node (native)
- Fixing the `rococo-native` feature error
- Launching a local network of two validators and one collator with Zombienet
- Verifying block production, backing and inclusion from logs
- Submitting successful and failing extrinsics and checking storage

## Architecture

| Concept | Role |
| --- | --- |
| **Pallet** | A reusable module that adds functionality to a runtime |
| **Runtime** | The chain's state-transition logic, composed from pallets and compiled to Wasm |
| **Node** | The native process that runs networking, RPC, block import and the runtime |
| **Collator** | A parachain node that builds block candidates |
| **Relay Chain validator** | Validates and backs parachain candidates, providing shared security |
| **Parachain** | An independent chain with its own runtime, state and blocks |

```
User submits extrinsic
        |
        v
Collator (Charlie) receives it
        |
        v
Runtime executes it
        |
        v
Parachain block candidate is built
        |
        v
Relay Chain validators back and include it
```

## Repository layout

```
.
├── node/                  # Node executable and services
├── runtime/               # Runtime composition and configuration
├── pallets/
│   └── template/
│       └── src/
│           ├── lib.rs     # Pallet logic
│           ├── mock.rs    # Mock runtime for tests
│           ├── tests.rs   # Unit tests
│           └── weights.rs
├── zombienet.toml         # Local network topology
└── Cargo.toml             # Workspace definition
```

## Prerequisites

- Windows 11 with WSL2 and Ubuntu (or any Linux environment)
- Rust (stable) with the Wasm target
- Linux build dependencies
- Roughly 20 GB of free disk space and plenty of patience: the node build took about **250 minutes** on my machine

```bash
sudo apt update
sudo apt install -y build-essential git clang curl libssl-dev llvm libudev-dev make protobuf-compiler pkg-config

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable
rustup target add wasm32-unknown-unknown
rustup component add rust-src
```

## Getting started

```bash
git clone https://github.com/paritytech/polkadot-sdk-parachain-template.git myrepo
cd myrepo
```

Then apply the changes described below.

## The pallet change

In `pallets/template/src/lib.rs`, a custom error was added:

```rust
#[pallet::error]
pub enum Error<T> {
    NoneValue,
    StorageOverflow,
    ZeroNotAllowed,
}
```

and a validation rule inside `do_something`:

```rust
ensure!(bn > 0, Error::<T>::ZeroNotAllowed);
```

| Call | Result |
| --- | --- |
| `do_something(0)` | Rejected with `ZeroNotAllowed` |
| `do_something(42)` | Accepted; storage updated, `SomethingStored` emitted |

A failed call is still included in a block and still pays a fee. Block inclusion does not mean successful execution.

## Runtime integration

A pallet only becomes part of the chain once it is registered and configured.

```rust
// runtime/src/lib.rs
#[runtime::pallet_index(50)]
pub type TemplatePallet = pallet_parachain_template;
```

```rust
// runtime configuration
impl pallet_parachain_template::Config for Runtime {
    type RuntimeEvent = RuntimeEvent;
    type WeightInfo =
        pallet_parachain_template::weights::SubstrateWeight<Runtime>;
}
```

The pallet index identifies the pallet in encoded calls and metadata. It is not an execution priority.

## Testing the pallet

```bash
cargo fmt --all
CARGO_BUILD_JOBS=2 cargo check -p pallet-parachain-template
CARGO_BUILD_JOBS=2 cargo test  -p pallet-parachain-template
```

Expected result: 5 tests pass, including `tests::zero_value_is_rejected`.

```
running 5 tests
test mock::test_genesis_config_builds ... ok
test mock::__construct_runtime_integrity_test::runtime_integrity_tests ... ok
test tests::it_works_for_default_value ... ok
test tests::zero_value_is_rejected ... ok
test tests::correct_error_for_none_value ... ok

test result: ok. 5 passed; 0 failed
```

`CARGO_BUILD_JOBS=2` limits parallel compilation so memory-constrained machines do not run out of RAM.

## Building

The root `Cargo.toml` lists the node as a workspace member but not a default member:

```toml
[workspace]
default-members = ["pallets/template", "runtime"]
members = ["node", "pallets/template", "runtime"]
resolver = "2"
```

So build in two steps:

```bash
# Pallet and runtime (runtime compiles to Wasm)
CARGO_BUILD_JOBS=2 cargo build --release

# Node (native executable)
CARGO_BUILD_JOBS=2 cargo build --release -p parachain-template-node
```

Output: `target/release/parachain-template-node`

### Fixing the `rococo-native` error

Running the node initially failed with:

```
'rococo-local' only supported with 'rococo-native' feature enabled.
```

The template targets a local Rococo Relay Chain, but the node build lacked native support for it. The fix, in `node/Cargo.toml`:

```toml
polkadot-cli = { version = "31.0.0", default-features = false, features = ["rococo-native"] }
```

Rebuild the node afterwards.

> **Version note:** Rococo has since been retired as a public testnet, and the template and its dependency versions change over time. Check the current template for the relay chain name and feature flags before copying these values.

## Running the local network

### 1. Network topology (`zombienet.toml`)

```toml
[relaychain]
default_command = "polkadot"
chain = "rococo-local"

[[relaychain.nodes]]
name = "alice"
validator = true

[[relaychain.nodes]]
name = "bob"
validator = true

[[parachains]]
id = 1000

[parachains.collator]
name = "charlie"
ws_port = 9988
command = "parachain-template-node"
```

| Node | Role |
| --- | --- |
| Alice | Relay Chain validator |
| Bob | Relay Chain validator |
| Charlie | Parachain collator (runs `parachain-template-node`) |

### 2. Binaries

Place these in `./bin/`:

```
bin/
├── zombienet                  # v1.3.140
├── polkadot                   # v1.21.2
├── polkadot-prepare-worker    # v1.21.2
└── polkadot-execute-worker    # v1.21.2
```

All three Polkadot binaries must be the same version and commit. Verify with:

```bash
./bin/polkadot --version
```

### 3. Launch

```bash
export PATH="$PWD/bin:$PWD/target/release:$PATH"

./bin/zombienet spawn \
  --provider native \
  -d ./zombienet-data \
  zombienet.toml
```

| Argument | Meaning |
| --- | --- |
| `spawn` | Start the network |
| `--provider native` | Run node processes directly on the machine |
| `-d` | Directory for network data |
| `zombienet.toml` | Network configuration |

## Verifying the network

Do not rely on Zombienet's success message alone. Look for these log lines.

Collator (Charlie):

```
[Parachain] Is collating: yes
[Parachain] Prepared block for proposing at 1
[Parachain] Pre-sealed block
[Parachain] Imported #1
```

Relay Chain:

```
Update at relay chain block #15 - backed #2, included #1
```

- **Backed:** the parachain candidate received the required validator backing.
- **Included:** the candidate was included through the Relay Chain's parachain inclusion process.

You can also query the collator's RPC endpoint and confirm the block height keeps increasing.

## Interacting with the chain

1. Open [Polkadot.js Apps](https://polkadot.js.org/apps/) and connect to the collator's WebSocket RPC endpoint, for example `ws://127.0.0.1:36131`.
   The port is assigned at launch, so use the one shown in your own logs.
2. Confirm the connection: `system_chain` should return `Local Testnet`.
3. Go to **Developer → Extrinsics**, select `templatePallet.doSomething` and submit:

| Input | Expected events |
| --- | --- |
| `0` | `system.ExtrinsicFailed`, `templatePallet.ZeroNotAllowed`, `balances.Withdraw`, `transactionPayment.TransactionFeePaid` |
| `42` | `system.ExtrinsicSuccess`, `templatePallet.SomethingStored` |

4. Go to **Developer → Chain State**, select `templatePallet.something()` and confirm it now returns `{ blockNumber: 42 }`.

Polkadot.js Apps finds `templatePallet` automatically because the runtime metadata (`state_getMetadata`) describes every pallet, call, storage item and event.

## Troubleshooting

| Problem | Likely cause and fix |
| --- | --- |
| `'rococo-local' only supported with 'rococo-native'` | Enable the `rococo-native` feature on `polkadot-cli` in `node/Cargo.toml`, then rebuild |
| `cargo build --release` finishes but there is no node binary | The node is not a default workspace member. Build it with `-p parachain-template-node` |
| Build runs out of memory | Lower `CARGO_BUILD_JOBS` (for example to `1` or `2`) |
| Zombienet cannot find `polkadot` or the collator | Re-run the `export PATH=...` line in the same shell |
| Relay Chain nodes fail to start or behave oddly | Check that `polkadot`, `polkadot-prepare-worker` and `polkadot-execute-worker` are the same version |
| Cannot connect from Polkadot.js Apps | Check the collator's actual WebSocket port in the Zombienet logs |

## Results

- [x] Environment set up on WSL2 and Ubuntu
- [x] Template pallet modified with zero-value validation
- [x] Five pallet tests passing
- [x] Pallet registered in the runtime with `Config` implemented
- [x] Runtime and node compiled
- [x] `rococo-native` feature enabled
- [x] Local network launched (Alice, Bob, Charlie, parachain ID 1000)
- [x] Block production, backing and inclusion verified
- [x] Successful and failing extrinsics submitted
- [x] Persistent storage change verified

<img width="959" height="500" alt="Screenshot 2026-12-06 110139" src="https://github.com/user-attachments/assets/37170958-2831-4af4-b7f2-9a52979ea468" />


## Roadmap: OmniLend

- [ ] Custom lending and borrowing pallets
- [ ] Collateral management and liquidation
- [ ] Cross-chain communication with XCM
- [ ] Zero-knowledge verification within the runtime
- [ ] Transaction lifecycle deep dive (extrinsic to storage to Relay Chain inclusion)

## Further reading

- [Polkadot SDK documentation](https://docs.polkadot.com/)
- [Polkadot SDK Parachain Template](https://github.com/paritytech/polkadot-sdk-parachain-template)
- [Zombienet](https://github.com/paritytech/zombienet)
- [Polkadot.js Apps](https://polkadot.js.org/apps/)

## License

Add your license here. The upstream template has its own license, so check it before reusing its code.
