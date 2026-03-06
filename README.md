# Subdomain Finder

A Rust tool to find subdomains of a given domain using crt.sh.

## Features

- Fetches subdomains from crt.sh
- Handles wildcards and multiple subdomains per certificate
- Sorts and deduplicates results
- Written in idiomatic Rust (no unwrap/expect)

## Installation

### Prerequisites

- Rust (stable toolchain)
- Cargo (Rust package manager)
- OpenSSL development libraries

On Fedora:
```bash
sudo dnf install openssl-devel
```

On Ubuntu/Debian:
```bash
sudo apt-get install libssl-dev
```

### Build

```bash
git clone https://github.com/yourusername/subdomain_finder.git
cd subdomain_finder
cargo build --release
```

## Usage

```bash
./target/release/subdomain_finder <domain>
```

Example:
```bash
./target/release/subdomain_finder example.com
```

## Example Output

```
*.example.com
AS207960 Test Intermediate - example.com
dev.example.com
example.com
m.example.com
m.testexample.com
products.example.com
subjectname@example.com
support.example.com
user@example.com
www.example.com
```

## How It Works

The tool queries crt.sh (Certificate Transparency logs) for certificates containing the specified domain. It then extracts all subdomains from the certificate's `name_value` field, handles cases where multiple subdomains are listed in a single entry (separated by newlines), and returns a sorted, deduplicated list.

## Is this real world ?
No, this repo has been created to test Mistral code generation capabilities.