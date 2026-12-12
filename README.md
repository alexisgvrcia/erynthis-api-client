## `Erynthis` - API Client Request

<div align="center">
<img src="assets/og-image.png" width="650" alt="Erynthis API client">

![Rust](https://img.shields.io/badge/Rust-111111?style=for-the-badge&logo=rust&logoColor=white)
[![GPUI](https://img.shields.io/badge/GPUI-111111?style=for-the-badge)](https://gpui.rs/)

</div>

## What is Erynthis?

A native desktop API testing client built with Rust and GPUI for macOS, Windows, and Linux.

### Features

- **HTTP Requests** - GET, POST, PUT, DELETE, PATCH, HEAD, OPTIONS, and custom methods
- **Multiple Body Types** - Text, JSON, XML, YAML, URL-encoded forms, multipart text fields, binary files, and GraphQL
- **Workspace** - Folders, environments, variables, authentication, and local request history
- **Response Inspection** - Status, timing, headers, formatted JSON, and HTML preview

## Installation

**Requirements:** Rust 1.92 or newer. On macOS, install the Xcode Command Line Tools (`xcode-select --install`). On Windows, HTML preview needs the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). On Linux, install the [build dependencies listed in CI](.github/workflows/release.yml), including WebKitGTK 4.1.

1. **Clone the repository**

   ```bash
   git clone https://github.com/alexisgvrcia/erynthis-api-client.git
   cd erynthis-api-client
   ```

2. **Run in development mode**

   ```bash
   cargo run --locked
   ```

3. **Build for production**

   ```bash
   cargo build --release --locked
   ```

## License

[![LICENSE - MIT by alexisgvrcia](https://img.shields.io/badge/LICENSE-MIT-111111?style=for-the-badge&labelColor=111111&logo=open-source-initiative&logoColor=white)](LICENSE)
