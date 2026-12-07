# AzeriTV

Rust + Slint Android live-TV launcher focused on Azerbaijan and Türkiye.

## Current MVP

- Native Rust/Slint animated dark interface.
- Official broadcaster websites for AzTV, İctimai TV, CBC Sport, TRT 1, TRT Haber and TRT Spor.
- Opens broadcaster pages using Android `ACTION_VIEW`.
- ARM64 Android APK workflow through GitHub Actions.
- DVB-T2 status placeholder for a future compatible USB tuner module.

## Important limitations

This is an initial launcher, not yet a full embedded IPTV player. The first version opens official broadcaster pages in the browser because each broadcaster controls its own player, regional availability and playback rights. Direct HLS endpoints are intentionally not guessed or scraped.

The DVB-T2 module is not implemented yet. Android USB tuner support depends on the exact tuner chipset, firmware, Android USB Host support and a compatible demodulator driver. A USB receiver is not automatically compatible with every Android phone.

## Build locally

Install Rust stable and Android NDK, then:

```bash
rustup target add aarch64-linux-android
cargo install cargo-apk2 --locked
cargo apk2 build --target aarch64-linux-android --lib --release
```

For a desktop UI preview:

```bash
cargo run --bin azeritv-desktop
```

## GitHub Actions

1. Create a GitHub repository named `AzeriTV`.
2. Upload the contents of this folder to the repository root.
3. Open **Actions → Build Android APK → Run workflow**.
4. Download the `AzeriTV-arm64-debuggable` artifact from the completed workflow.

The workflow builds an unsigned/debuggable APK artifact suitable for local testing. A Play Store release needs a separately configured signing key stored as GitHub Actions secrets.

## Roadmap

- [ ] Embedded HLS player with Android Media3 bridge.
- [ ] EPG / programme guide.
- [ ] Search, favorites and M3U import.
- [ ] Offline DVB-T2 scanning after the tuner model is known.
- [ ] Device testing and release signing.
