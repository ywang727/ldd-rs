# ldd-rs: Linux Device Drivers in Rust 

[![Rust](https://img.shields.io/badge/Rust-1.82+-orange.svg)](https://www.rust-lang.org)
[![Kernel](https://img.shields.io/badge/Linux-7.07+-blue.svg)](https://kernel.org)
[![License](https://img.shields.io/badge/License-GPL--2.0-green.svg)](LICENSE)

An educational project dedicated to rewriting the classic examples from **"Linux Device Drivers, 3rd Edition" (LDD3)** using modern, safe **Rust**.

## Project Overview

`ldd-rs` is a learning and hands-on project that aims to port and rewrite the classic C-based driver examples from **"Linux Device Drivers, 3rd Edition" (LDD3)** into **Rust**, utilizing the official Rust support in modern Linux kernels.

With the Linux kernel's growing ecosystem around Rust, writing drivers in Rust offers memory safety, modern abstractions, and concurrency guarantees. This repository serves as a step-by-step roadmap for:
- Learning how to interface with the kernel's internal C APIs via Rust bindings.
- Designing safe wrappers around unsafe kernel abstractions.
- Demonstrating the safety advantages of Rust over C when managing kernel resources (e.g., memory allocation, locking, device registration).

---

## Environment Setup

Before compiling the Rust kernel modules, you must set up a kernel compilation environment with Rust support enabled. 

Please refer to the step-by-step [ Setup Guide](setup_en.md) (Ubuntu 26.04 LTS + Kernel 7.07 / Rust 1.82) for details.

---

## Roadmap & Progress

This repository is structured chapter-by-chapter following the LDD3 book. I am progressively rewriting the original examples:

| Chapter | Topic | Original C Module | Rust Module | Status |
| :--- | :--- | :--- | :--- | :---: |
| **Ch 2** | Building and Running Modules | `hello` | `rust_hello` | Planned |
| **Ch 3** | Char Drivers | `scull` | `rust_scull` | Planned |
| **Ch 5** | Concurrency and Race Conditions | `scull` (locking) | `rust_scull_mutex` | Planned |
| **Ch 6** | Advanced Char Driver Operations | `scullpipe` / `scullsingle` | — | Planned |
| **Ch 7** | Time, Delays, and Deferred Work | `jit` / `jiq` | — | Planned |
| **Ch 8** | Allocating Memory | `scullc` / `scullp` | — | Planned |
| **Ch 9** | Communicating with Hardware | `short` | — | Planned |
| **Ch 10** | Interrupt Handling | `short` (irq) | — | Planned |
| **Ch 12** | PCI Drivers | `pci` | — | Planned |
| **Ch 13** | USB Drivers | `usb` | — | Planned |
| **Ch 15** | Memory Mapping and DMA | `sbull` | — | Planned |
| **Ch 16** | Block Drivers | `sbull` | — | Planned |
| **Ch 17** | Network Drivers | `snull` | — | Planned |

---

## Getting Started

Once your environment is set up according to the [Setup Guide](setup_en.md), you can compile modules using the kernel's Kbuild system.

### 1. Configure rust-analyzer (IDE support)

Edit [`ldd-config.sh`](ldd-config.sh) to match your environment:

```bash
export KERNEL_DIR="/path/to/your/linux-kernel"
export RUSTUP_TOOLCHAIN="1.82.0-x86_64-unknown-linux-gnu"
```

Then register a module with rust-analyzer (run once per new module):

```bash
chmod +x gen-ra.sh
./gen-ra.sh add 02_scull
```

This generates/updates the root-level `rust-project.json` that rust-analyzer
uses for **code navigation and auto-completion**. Restart rust-analyzer after
running this command:

> `Ctrl+Shift+P` → `rust-analyzer: Restart Server`

Other available commands:

```bash
./gen-ra.sh list            # list all registered modules
./gen-ra.sh remove 02_scull # unregister a module
./gen-ra.sh init            # (re)initialize kernel crates only
```

### 2. Build a Module

Go to a specific module subdirectory and run:

```bash
cd 02_scull
make
```

### 3. Load & Unload Module

```bash
# Insert the module
make load  
# or
sudo insmod rust_scull.ko
sudo modprobe rust_scull

# Check the kernel log
dmesg | tail -n 10

# Remove the module
make unload
# or
sudo rmmod rust_scull
sudo modprobe -r rust_scull

---

## Contributing

Contributions, issues, and discussions are welcome! If you find any memory safety issues, suboptimal code patterns, or outdated APIs, feel free to open a Pull Request. Let's make kernel Rust development safer and more accessible together.

## License

This project is licensed under the **GPL-2.0** License (in compliance with the Linux Kernel licensing requirements).
