# Building dua-cli on Linux AMD64

This guide provides detailed instructions for building `dua-cli` on Linux AMD64 systems, including options for building without root privileges.

## Table of Contents

- [Quick Start (With Root)](#quick-start-with-root)
- [Building Without Root](#building-without-root)
- [System Requirements](#system-requirements)
- [Dependencies](#dependencies)
- [Building](#building)
- [Testing](#testing)
- [Troubleshooting](#troubleshooting)

---

## Quick Start (With Root)

If you have root/sudo access:

```bash
# Install system dependencies (Ubuntu/Debian)
sudo apt-get update
sudo apt-get install -y build-essential curl xz-utils liblz4-tool

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Clone and build
git clone https://github.com/Byron/dua-cli.git
cd dua-cli
make target/release/dua

# The binary is now available at target/release/dua
./target/release/dua --version
```

For RHEL/CentOS/Fedora:

```bash
sudo dnf install -y gcc make curl xz lz4

# Then follow the same Rust installation and build steps above
```

---

## Building Without Root

### Overview

You can build `dua-cli` entirely in your home directory without root privileges. The key steps are:

1. Install Rust using rustup (no root required)
2. Build with statically-linked dependencies or skip optional features
3. Use pre-compiled system tools or build them from source

### Step 1: Install Rust (No Root Required)

```bash
# Download and install rustup to ~/.cargo
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- --no-modify-path

# Add to your shell profile (~/.bashrc, ~/.zshrc, etc.)
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc

# Verify installation
rustc --version
cargo --version
```

### Step 2: Clone the Repository

```bash
cd ~
git clone https://github.com/Byron/dua-cli.git
cd dua-cli
```

### Step 3: Build dua-cli

The core build requires no system dependencies beyond a working Rust toolchain:

```bash
# Basic build (includes all default features)
cargo build --release

# The binary is at target/release/dua
./target/release/dua --version
```

If you encounter issues with system dependencies, you can build with minimal features:

```bash
# Build without optional features
cargo build --release --no-default-features
```

Or select specific features:

```bash
# With TUI but without trash and arrow report
cargo build --release --no-default-features --features tui-crossplatform

# With arrow report but no TUI
cargo build --release --no-default-features --features arrow-report
```

### Optional: Using Makefile Without Root

Most Makefile targets work without root:

```bash
# Build debug version
make target/debug/dua

# Build release version
make target/release/dua

# Run tests (no root required)
make unit-tests
make journey-tests

# Check code formatting
make check-fmt

# Run lints
make clippy
```

Some Makefile targets require additional tools (see Optional Tools below).

---

## System Requirements

### Minimum Requirements

- **OS**: Linux (kernel 3.2+, glibc 2.17+ or musl)
- **Architecture**: x86_64 (AMD64)
- **Disk Space**: ~500 MB for build artifacts
- **RAM**: 2 GB minimum, 4 GB recommended
- **Rust**: 1.83.0 or later

### Recommended

- **CPU**: Multi-core processor (for faster parallel builds)
- **RAM**: 8 GB (for faster compilation)

---

## Dependencies

### Required

#### 1. Rust Toolchain

**Version**: 1.83.0 or later

**Installation (No Root Required)**:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Update Rust**:
```bash
rustup update
```

#### 2. C/C++ Compiler and Make

These are typically pre-installed, but if needed:

**With Root (Ubuntu/Debian)**:
```bash
sudo apt-get install build-essential
```

**With Root (RHEL/Fedora)**:
```bash
sudo dnf install gcc make
```

**Without Root**:
- Use the system compiler if available (`gcc --version` to check)
- If not available, request your system administrator to install
- Or use a container/module system if available on your HPC cluster

### Optional System Libraries

For the full feature set, you may want:

**Ubuntu/Debian (with root)**:
```bash
sudo apt-get install -y xz-utils liblz4-tool musl-tools
```

**RHEL/Fedora (with root)**:
```bash
sudo dnf install -y xz lz4
```

**Without Root**:
These are only needed for specific advanced features (compression formats). The standard build works without them.

### Optional Development Tools

For development and testing:

```bash
# Install without root (into ~/.cargo/bin)
cargo install hyperfine      # For benchmarking (make benchmark)
cargo install watchexec-cli  # For continuous testing
cargo install cargo-audit    # For security audits
```

**For profiling** (requires root):
```bash
sudo apt-get install valgrind  # For make profile
```

---

## Building

### Using Make (Recommended)

The Makefile provides convenient targets:

```bash
# Show all available targets
make help

# Build debug version (faster compile, slower runtime)
make target/debug/dua

# Build release version (slower compile, faster runtime)
make target/release/dua

# Run all checks and tests
make tests
```

### Using Cargo Directly

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Build with specific features
cargo build --release --features arrow-report,tui-crossplatform

# Build without default features
cargo build --release --no-default-features

# Check without building
cargo check
```

### Feature Flags

Available features:

- `tui-crossplatform` (default): Terminal UI support
- `trash-move` (default): Move to trash functionality
- `arrow-report` (default): Apache Arrow report generation

Examples:

```bash
# Minimal build (CLI only)
cargo build --release --no-default-features

# With TUI only
cargo build --release --no-default-features --features tui-crossplatform

# With Arrow reports only
cargo build --release --no-default-features --features arrow-report

# Custom combination
cargo build --release --no-default-features --features tui-crossplatform,arrow-report
```

### Build Output

After building, the binary will be located at:
- Debug: `target/debug/dua`
- Release: `target/release/dua`

### Installation

To install to `~/.cargo/bin` (no root required):

```bash
cargo install --path .
```

Or manually copy the binary:

```bash
# Install to ~/bin
mkdir -p ~/bin
cp target/release/dua ~/bin/
echo 'export PATH="$HOME/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

---

## Testing

### Unit Tests

```bash
# Run all unit tests
make unit-tests

# Or with cargo directly
cargo test

# Test specific features
cargo test --no-default-features --features trash-move
```

### Journey Tests

Integration tests that verify end-to-end functionality:

```bash
# Run journey tests
make journey-tests

# Or directly
./tests/stateless-journey.sh target/debug/dua
```

### All Tests

```bash
# Run everything
make tests
```

### Continuous Testing

With `watchexec` installed:

```bash
# Re-run unit tests on file changes
make continuous-unit-tests

# Re-run journey tests on file changes
make continuous-journey-tests
```

### Pre-Push Checks

Before committing/pushing:

```bash
make check-pre-push
```

This runs:
- Code formatting checks
- Lints (clippy)
- All tests

---

## Benchmarking

If you have `hyperfine` installed:

```bash
make benchmark
```

Or manually:

```bash
hyperfine './target/release/dua /path/to/test'
```

---

## Profiling (Linux Only, Requires Root)

For performance profiling:

```bash
# Requires valgrind (sudo apt-get install valgrind)
make profile
```

This generates a `callgrind.profile` file with performance data.

---

## Using Docker (Alternative)

If you prefer a containerized environment:

```bash
# Build and enter development container
make interactive-developer-environment-in-docker

# Inside the container, build normally
cargo build --release
```

This provides a consistent build environment regardless of your host system.

---

## Troubleshooting

### Issue: `rustc` not found

**Solution**: Ensure Rust is installed and in your PATH:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Issue: Rust version too old

**Solution**: Update Rust:
```bash
rustup update
```

### Issue: Linker errors (cannot find `-lgcc_s`)

**Solution**: You may need a C compiler. If you don't have root, try:
```bash
# Build for musl target (statically linked)
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
```

The binary will be at `target/x86_64-unknown-linux-musl/release/dua`

### Issue: Out of memory during build

**Solution**: Reduce parallel compilation:
```bash
# Use fewer parallel jobs (default is number of CPUs)
cargo build --release -j 2
```

Or build in debug mode first (uses less memory):
```bash
cargo build
```

### Issue: `permission denied` when running tests

**Solution**: Make sure test scripts are executable:
```bash
chmod +x tests/stateless-journey.sh
```

### Issue: Arrow/Parquet build failures

**Solution**: Build without the arrow-report feature:
```bash
cargo build --release --no-default-features --features tui-crossplatform,trash-move
```

### Issue: Slow build times

**Solutions**:
- Use a debug build for development: `cargo build` (no `--release`)
- Enable incremental compilation (already default)
- Use `cargo check` instead of `cargo build` when you just want to verify code compiles
- Consider using `sccache` or `mold` linker for faster builds

### Issue: Cannot write to `~/.cargo`

**Solution**: Set a custom CARGO_HOME:
```bash
mkdir -p ~/my-cargo
export CARGO_HOME=~/my-cargo
export PATH="$CARGO_HOME/bin:$PATH"

# Add to your shell profile
echo 'export CARGO_HOME=~/my-cargo' >> ~/.bashrc
echo 'export PATH="$CARGO_HOME/bin:$PATH"' >> ~/.bashrc
```

---

## Building for Different Linux Distributions

### Static Binary (Portable)

Build a static binary that works on any Linux system:

```bash
# Add musl target
rustup target add x86_64-unknown-linux-musl

# Build static binary
cargo build --release --target x86_64-unknown-linux-musl

# Binary is at target/x86_64-unknown-linux-musl/release/dua
# This binary has no dynamic dependencies
```

### Alpine Linux

```bash
apk add rust cargo make
cargo build --release
```

### Arch Linux

```bash
pacman -S rust make
cargo build --release
```

---

## Performance Tips

### Link-Time Optimization (LTO)

Already enabled in the release profile, but you can verify in `Cargo.toml`:

```toml
[profile.release]
lto = "fat"
```

### Native CPU Optimizations

Build optimized for your specific CPU:

```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

**Warning**: This binary may not work on other CPUs.

### Parallel Builds

Cargo automatically uses all CPU cores. To limit:

```bash
cargo build --release -j 4  # Use only 4 cores
```

---

## HPC/Cluster Environments

### Using Environment Modules

Many HPC systems use environment modules:

```bash
# Load rust module (if available)
module load rust

# Or gcc for compilation
module load gcc

# Then build normally
cargo build --release
```

### Building in User Space

All the "Without Root" instructions apply. Additionally:

```bash
# Use local prefix for any tools you build
export PREFIX=$HOME/.local
export PATH=$PREFIX/bin:$PATH
export LD_LIBRARY_PATH=$PREFIX/lib:$LD_LIBRARY_PATH
export PKG_CONFIG_PATH=$PREFIX/lib/pkgconfig:$PKG_CONFIG_PATH
```

### Submitting Build Jobs

For very large builds on HPC:

```bash
#!/bin/bash
#SBATCH --job-name=dua-build
#SBATCH --time=01:00:00
#SBATCH --cpus-per-task=8
#SBATCH --mem=16G

source $HOME/.cargo/env
cd $HOME/dua-cli
cargo build --release -j $SLURM_CPUS_PER_TASK
```

---

## Additional Resources

- **Main README**: See [README.md](README.md) for usage instructions
- **Arrow Reports**: See [ARROW_REPORT_GUIDE.md](ARROW_REPORT_GUIDE.md) for data analysis features
- **GitHub Repository**: https://github.com/Byron/dua-cli
- **Rust Book**: https://doc.rust-lang.org/book/
- **Cargo Book**: https://doc.rust-lang.org/cargo/

---

## Getting Help

If you encounter issues:

1. Check the [Troubleshooting](#troubleshooting) section above
2. Review existing GitHub issues: https://github.com/Byron/dua-cli/issues
3. Open a new issue with:
   - Your Linux distribution and version (`cat /etc/os-release`)
   - Rust version (`rustc --version`)
   - Complete error message
   - Build command you used

---

## Contributing

Before submitting pull requests:

```bash
# Format code
cargo fmt

# Run lints
make clippy

# Run tests
make tests

# Or all at once
make check-pre-push
```

See the main [README.md](README.md) for more contribution guidelines.

---

## License

MIT License - see [LICENSE](LICENSE) for details.

