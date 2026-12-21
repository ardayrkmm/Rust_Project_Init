# Template: cli

## Tujuan

Template `cli` menghasilkan aplikasi command-line Rust dengan argument parsing menggunakan Clap.

## Cocok untuk

- Command-line tools
- Utilities dan scripts
- Aplikasi dengan subcommands
- Tools dengan konfigurasi kompleks

## Tidak cocok untuk

- Web servers
- Library crates
- GUI applications

## Struktur yang dihasilkan

```
project-name/
├── Cargo.toml
├── README.md
├── .gitignore
└── src/
    └── main.rs
```

## Dependencies

- **clap 4.5** - Argument parsing dengan derive API
- **anyhow 1.0** - Error handling

## Features

- Subcommand structure
- Argument validation
- Help text generation
- Version information
- Error handling dengan anyhow

## Cara menggunakan

```bash
rust-project-init generate --name my_cli --template cli
cd my_cli
cargo run -- run --input example.txt
cargo run -- --help
```

## Validasi

Generated project harus:
- Lolos `cargo check`
- Lolos `cargo test`
- Lolos `cargo clippy`
- Help text ditampilkan dengan `--help`
- Subcommands berfungsi

## Contoh output

```bash
$ cargo run -- run --input file.txt
Processing: file.txt

$ cargo run -- --help
A CLI application

Usage: my_cli [COMMAND]

Commands:
  run   Run the main operation
  help  Print this message or the help of the given subcommand(s)
```
