# 🧰 util

> All the utils I need for daily work.

A personal collection of small tools and scripts, each built to solve one everyday problem. Projects are written in whatever language fits best: Rust, Python, TypeScript, shell, and more.

## 📦 What's inside

| Util | Language | Description |
| --- | --- | --- |
| [`addblocker`](./addblocker) | Rust | A local DNS server for blocking ads. Work in progress: it currently listens on `127.0.0.1:5300` and logs incoming DNS packets. |
| [`kill-abandoned.sh`](./kill-abandoned.sh) | Bash | Finds and terminates abandoned (orphaned) processes and leftover headless browsers on macOS. |

## 🚀 Usage

### addblocker

```sh
cd addblocker
cargo run
```

### kill-abandoned.sh

```sh
./kill-abandoned.sh                 # dry run: list candidates only
./kill-abandoned.sh --kill          # ask before terminating each one
./kill-abandoned.sh --kill --yes    # terminate all without asking
```

Run `./kill-abandoned.sh --help` for all options.

## 🗂️ Repository layout

Each util lives in its own folder (or as a single script at the root) and is self-contained, with its own build setup and dependencies.
