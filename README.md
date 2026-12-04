<div align="center">

# NoBook

A lightweight, native desktop kanban board written in Rust. Built with [`egui`](https://github.com/emilk/egui) for a fast and responsive UI.

![Rust](https://img.shields.io/badge/Language-Rust-orange)
![GUI](https://img.shields.io/badge/GUI-egui-blue)
![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)
![License](https://img.shields.io/badge/License-MIT-green)

</div>

> ⚠️ This is an experimental open-source project. Expect rough edges and breaking changes.

## Features

- **Multiple boards** — create, switch between, and delete boards for different projects.
- **Customizable columns** — add, rename, or remove columns to match your workflow.
- **Task management** — create tasks with a title and description, and mark them as complete.
- **Auto-save** — every change is saved automatically to a local JSON file.
- **Smooth scrolling** — horizontal scrolling for columns, vertical for tasks.
- **Native look** — follows your system's light or dark theme.

## Getting Started

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (stable, 2021 edition)

### Build and run

```bash
git clone https://github.com/zxctako25/nobook.git
cd nobook
cargo run --release
```

The compiled binary will be at `target/release/nobook` (`nobook.exe` on Windows).

## Tech Stack

- [Rust](https://www.rust-lang.org/) (2021 edition)
- [eframe / egui](https://github.com/emilk/egui) — GUI framework
- [serde](https://serde.rs/) / `serde_json` — serialization
- [uuid](https://crates.io/crates/uuid) — unique identifiers
- [directories](https://crates.io/crates/directories) — cross-platform data paths

## Contributing

Contributions, issues, and feature requests are welcome! Check the [issues page](https://github.com/zxctako25/nobook/issues) or open a pull request.

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/my-feature`
3. Commit your changes: `git commit -m "Add my feature"`
4. Push the branch and open a pull request

## License

Distributed under the MIT License. See [`LICENSE`](LICENSE) for details.
