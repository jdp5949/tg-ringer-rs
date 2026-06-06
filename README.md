# tg-ringer (Rust)

Ring (call) and message any Telegram user from **your own account**, from Rust.

A thin wrapper over the native [tg-ringer Go binary](https://github.com/jdp5949/tg-ringer-go)
(a gotd/td userbot). On first use it downloads the binary for your OS/arch from the Go
project's GitHub release, caches it under `~/.cache/tg-ringer`, and runs it. Placing a
private Telegram call makes the target's phone **ring** (no audio — the ring is the
alert), then hangs up.

Part of the [tg-ringer](https://github.com/jdp5949/tg-ringer) family.

> **Why a wrapper?** The native-Rust Telegram crypto stack (grammers → glass_pumpkin
> → core2) currently has yanked transitive deps on crates.io and won't build. Wrapping
> the proven Go binary ships a working Rust crate today. Userbot = Telegram ToS gray
> area; use a throwaway account, low volume. Beta.

## Install

Download a prebuilt binary from [Releases](https://github.com/jdp5949/tg-ringer-rs/releases),
or with cargo:

```bash
cargo install --git https://github.com/jdp5949/tg-ringer-rs
```

(Requires `curl` on PATH for the one-time binary download.)

## CLI

```bash
tg-ringer login                # interactive setup + sign in
tg-ringer call +15551234567    # ring a number
tg-ringer call @user 30        # ring for 30s
tg-ringer msg  +15551234567 deploy finished
tg-ringer whoami
```

## Library

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tg_ringer::ring("+15551234567", 20)?;        // phone rings 20s
    tg_ringer::message("+15551234567", "heads up")?;
    Ok(())
}
```

Config + session are shared with the Go CLI (`~/.config/tg-ringer-go`). Get
`api_id` / `api_hash` at <https://my.telegram.org>. Use a **separate** account as the
userbot — you can't call yourself.

## License

MIT © jdp5949
