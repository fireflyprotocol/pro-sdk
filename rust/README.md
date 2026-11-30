# Bluefin Pro SDK for Rust

## Overview

The **Bluefin Pro SDK for Rust** allows developers to interact with the Bluefin Pro platform using generated client
libraries from OpenAPI 3.0 specifications. This SDK enables seamless interaction with REST and WebSocket APIs to perform
various trading operations, such as placing orders, withdrawing funds, and subscribing to market feeds.

To generate Rust client code:

```sh
cd tools
cargo run --bin apigen -- -l rust
```

## Features

- **REST API Client**: Interact with Bluefin Pro’s REST APIs to perform operations such as creating orders, managing
  accounts, and retrieving trading data.
- **WebSocket API Client**: Subscribable channels for real-time market data and updates, generated from OpenAPI specs.
- **Signature Utilities**: Built-in cryptographic utilities to sign `account_authorization`, `adjust_isolated_margin`, `update_leverage`, `create order` and `withdraw` requests securely.
- **Environment Support**: Example configurations and code provided to connect to **DEVNET** **TESTNET** or **MAINNET**
  environments.

---

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
bluefin-sdk = "1.0.0"
```

*Note*: Replace `1.0.0` with the latest version available.

### TLS Backends

The Rust SDK supports the following TLS modes:

- Default (`tls-native-tls`): Uses the platform-native TLS backend.
- Optional (`tls-rustls`): Uses `rustls` with `aws-lc-rs`.

To use rustls instead of the default native TLS backend:

```toml
[dependencies]
bluefin-pro = { version = "1.13.0", default-features = false, features = ["tls-rustls"] }
```

If you disable default features for any other reason, you must still enable exactly one TLS feature:

```toml
[dependencies]
bluefin-pro = { version = "1.13.0", default-features = false, features = ["tls-native-tls"] }
```

When using `tls-rustls`, SDK APIs initialize the rustls provider automatically. If you build your own reqwest or tungstenite clients, call `bluefin_pro::ensure_tls_runtime()` once during application startup before creating those clients.

---

## Resources and API Support

### REST APIs

The REST APIs are grouped by functionality and defined within the OpenAPI files located in the `resources` folder of the
repository. These APIs include:

- **Authentication**: Authenticate through Bluefin and get the Authorization token for REST API and WebSocket operations
- **Trade**: Place or cancel orders, fetch open orders.
- **Account Management**: View and manage user account information, update account leverage for market addresses.
- **Exchange Info**: View the public information of the exchange

> Example usage for REST APIs can be found in the `examples` folder.

> **Warning:** `HistoryExport::url` is a presigned link that anyone can use to download the account history export
> until it expires. Do not log the `HistoryExport` value or its `url`; its `Debug` output prints the link in full.
> See `examples/account-history-export.rs` for the request-then-poll flow.

### WebSocket APIs

WebSocket APIs enable real-time market data and event subscription. Documentation for WebSocket messages is available
within the OpenAPI specs in `resources/websocket-api.yaml` file.

- **Market**: Real-time market updates such as Ticker, Recent Trades, Oracle Price and more
- **Account**: Real-time account updates such as Order Updates, Balance Changes and more (requires authentication token)

> Example usage for WebSocket APIs can be found in the `examples` folder. Websocket examples are prefixed by `ws-`

---

## Examples

The SDK provides example code to demonstrate how to use the APIs.

- **Connecting to DEVNET, TESTNET or MAINNET**: The examples are configured for DEVNET, TESTNET and MAINNET environments. You can
  toggle between environments based on your use case.
- **Signing Requests**: Ensure secure interactions by leveraging the built-in signing utilities before making
  `account_authorization`, `adjust_isolated_margin`, `update_leverage`, `create order` and `withdraw` requests.

To run examples, navigate to the `examples` directory and execute them using:

```bash
cargo run --example <example_name>
```

> Replace `<example_name>` with the specific example file you wish to execute.
> The SDK provides test accounts with hex encoded ed25519 public key and private key available to run examples on DEVNET or TESTNET
> `example.rs` is a full example that shows how to use the SDK to perform multiple operations, including fetching account details, exchange info, creating an order,
> withdrawing funds, and listening to account and market updates.

---

## Utility Functions

The SDK comes with built-in support for signing specific API requests:

- **Sign `Create Order` Requests**: Cryptographically sign your order requests securely.
- **Sign `Withdraw` Requests**: Cryptographically sign your withdrawal requests.
- **Sign `Update Leverage` Requests**: Cryptographically sign your update leverage requests.
- **Sign `Adjust Isolated Margin` Requests**: Cryptographically sign your adjust isolated margin requests.
- **Sign `Account Authorization` Requests**: Cryptographically sign your account authorization requests.

For other API interactions, refer to the examples folder for detailed guidance.

---

## Questions?

If you encounter an issue or have any questions, please feel free to reach out via GitHub issues or the support team.
