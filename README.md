# Erynthis API Client

A native desktop HTTP client built in Rust with [GPUI](https://gpui.rs), the UI toolkit from Zed, and [GPUI Component](https://github.com/longbridge/gpui-component).

<img src="assets/og-image.png" width="650" alt="Erynthis design reference with a request sidebar, request editor, and response panel">

## Run

Install Rust 1.92 or newer. On macOS, install Apple's command-line tools with `xcode-select --install` if they're missing.

```sh
cargo run --locked
cargo test --locked
cargo build --release --locked
```

The release executable is `target/release/erynthis-api-client`. The native app was verified on macOS. Other systems can require the [GPUI platform dependencies](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md).

## Workspace

- Organize requests in folders, drag to reorder, and switch between local environments. Use `{{variable}}` in requests; active environment values take precedence over globals.
- Edit methods, query parameters, headers, timeouts, and authentication. The Params tab shows the generated URL as you edit. The body editor supports text, JSON, XML, YAML, URL-encoded forms, multipart text fields, binary files, and GraphQL.
- Inspect status, duration, size, and response headers. Copy the full raw or formatted body and browse a per-request history. Small HTML responses have a static preview. Use **Open URL in browser** on an HTML or redirect GET response to load the page normally, including JavaScript. The browser makes its own request with its own cookies, without Erynthis request headers.
- Press **⌘N** to create a request, **⌘Enter** to send it, or **⌘,** for settings. Use **Ctrl** in place of **⌘** on other platforms.

Requests, history, and settings are saved locally. On macOS, the first launch imports an existing Erynthis workspace from the previous version when available, without modifying that data. Set `ERYNTHIS_DATA_DIR` before launch to use an isolated workspace and skip automatic import.

Updates can be checked from Settings and downloaded from [Releases](https://github.com/alexisgvrcia/erynthis-api-client/releases).
The release workflow packages a universal macOS app, a Linux x86-64 archive, and a Windows x86-64 ZIP. A manual workflow run produces downloadable artifacts; a matching `v*` tag publishes them once all three builds pass.

## License

[MIT](LICENSE)
