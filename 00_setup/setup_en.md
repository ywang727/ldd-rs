Setting up a Linux kernel driver development environment with Rust support on Ubuntu 26.04 LTS mainly consists of two parts: **installing the Rust toolchain and dependencies**, and **configuring and compiling a Rust-enabled kernel**.

Below is the complete hands-on guide.

## 1. Install Basic Compilation Dependencies

First, update the system and install the basic packages required for compiling the kernel.

```bash
sudo apt update && sudo apt upgrade -y
sudo apt install -y build-essential libncurses-dev bison flex libssl-dev libelf-dev \
                    bc libudev-dev libpci-dev libiberty-dev libdw-dev autoconf llvm clang lld gawk
```

## 2. Install and Configure the Rust Toolchain

The Linux kernel has **extremely strict** requirements for the Rust toolchain version. You cannot simply use `apt install rustc`. You must use `rustup` to install a specific compiler version, and you must install the Rust source component required by the kernel.

### Install rustup

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Follow the prompts to select the default installation (option 1). Once completed, run:
source "$HOME/.cargo/env"
```

### Install bindgen

The kernel uses `bindgen` to automatically generate Rust bindings for C interfaces.

```bash
cargo install --locked bindgen-cli
```

## 3. Download and Configure the Linux Kernel Source Code

It is recommended to choose a newer stable kernel version (I am using Kernel 7.07) because early versions (such as 6.1 or 6.6) have very basic Rust support, and their APIs change significantly.

### Download the Kernel

```bash
https://www.kernel.org/pub/linux/kernel/v7.x/     
```

### Check the Rust Version Required by the Kernel

The Linux kernel source tree comes with a script that detects the Rust compiler version recommended/forced by the current kernel version. Run the following command in the root directory of the kernel source:

```bash
scripts/min-tool-version.sh rustc
```

> Note: It returned `1.78.0`, but later when compiling the source code, Rust support could not be enabled. Therefore, it was changed to `1.82.0`.

### Install the Specified Rust Version and Components

Assuming the kernel version requires `1.82.0` (please replace the version number with the actual output from the previous step):

```bash
cd kernel                         // Make sure to enter the kernel directory
export RUST_VERSION="1.82.0"         
rustup override set $RUST_VERSION
rustup component add rust-src
```

### Verify if the Environment Meets Rust Compilation Requirements

The kernel provides a very convenient script to check if your Rust environment is ready:

```bash
make LLVM=1 rustavailable
```

If it outputs **"Rust is available!"**, the toolchain configuration is successful. If it fails, it will prompt you with what is missing (e.g., incorrect bindgen version or missing rust-src).

## 4. Configure Kernel Options (Enable Rust)

### Inherit the Current System Configuration

Copy the configuration of the currently running Ubuntu kernel to your new kernel source directory as a base:

```bash
cp /boot/config-$(uname -r) .config
```

### Update the Configuration to Match the New Kernel

Since the kernel you downloaded (e.g., 6.12) is newer than the system's stock kernel, there will be many new configuration items. Using `olddefconfig` will automatically set all new options to their default values, saving you the hassle of pressing Enter repeatedly:

```bash
make LLVM=1 olddefconfig
```

### Resolve Ubuntu-Specific Certificate Errors (Critical)

After inheriting Ubuntu's configuration, secure boot-related certificate checks are enabled by default. Since you do not have Canonical's private key, compiling directly **will definitely fail** (prompting that the `.pem` file cannot be found). You must disable these certificate configurations using the script:

```bash
scripts/config --disable SYSTEM_TRUSTED_KEYS
scripts/config --disable SYSTEM_REVOCATION_KEYS
```

### Open the Configuration Menu

Since the Clang/LLVM toolchain is required to compile a kernel with Rust support, we need to append `LLVM=1` to all `make` commands:

```bash
make LLVM=1 menuconfig
```

### Modify the Following Key Configurations

In the kernel configuration menu, you must manually enable Rust support.

In the menu interface, use the arrow keys and Spacebar to make the following settings:

1. **Enable Rust support**:
   - Root Directory --> Check **`General setup`**
   - Find **`Rust support`** and mark it as `[*]` (Enable). *(If it is greyed out and cannot be selected, it means the previous `rustavailable` check did not pass, or some prerequisite conditions for `CONFIG_RUST` are not met.)*
2. **Configure optional sample modules (for easy testing)**:
   - Root Directory --> **`Kernel hacking`** --> **`Sample kernel modules`**
   - Find **`Rust samples`**, expand it, and compile the samples (like `Minimal`) as a module `[M]`.
3. **Disable unnecessary debugging certificates (enabled by default in Ubuntu, which causes local compilation to fail)**:
   - Root Directory --> **`Cryptographic API`** --> **`Certificates for cryptographic keys`**
   - Clear `Additional X.509 keys for default system keyring` (make it an empty string).
   - Return to the main menu, enter **`System certificates`**, and clear the certificate paths in `System trusted keyrings`.

Save and exit (Save -> Exit).

## 5. Compile and Install the Kernel

Once the configuration is complete, start multi-core parallel compilation:

```bash
# Compile the kernel and modules (LLVM=1 must be included)
make LLVM=1 -j$(nproc)

# Install kernel modules
sudo make LLVM=1 modules_install

# Install the kernel binary
sudo make LLVM=1 install
```

After compilation is finished, update the Grub bootloader:

```bash
sudo update-grub
```

## 6. Reboot and Verification

Reboot the system to boot into the newly compiled kernel:

```bash
sudo reboot
```

After rebooting, verify if the current kernel is the one you compiled and if the Rust module works correctly:

```bash
uname -r

sudo modprobe rust_minimal

dmesg | tail -n 20
```

If you see output messages similar to `Rust minimal sample (init):`, it indicates that your Rust Linux driver development environment has been successfully set up! You can now start writing your own `arch/rust` or independent driver modules.
