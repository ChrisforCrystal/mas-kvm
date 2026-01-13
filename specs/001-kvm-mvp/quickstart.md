# Quickstart: KVM MVP

## Prerequisites

- **OS**: Linux Host (x86_64) with `/dev/kvm` access.
  - **macOS Users**: You CANNOT run this natively on macOS. KVM is Linux-specific.
  - **Lima Users**: You CAN use Lima if you enable **Nested Virtualization**.
    ```bash
    # Start a new instance with nested virtualization allowed
    limactl start --name=kvm-dev template://default --set='.nestedVirtualization=true'
    ```
- **Hardware**: Intel VT-x or AMD-V enabled in BIOS/Hypervisor.
- **Dependencies**: Rust toolchain, `gcc` (for kvm bindings).

## Building

```bash
cargo build
```

## Running

```bash
# Must be run where /dev/kvm is accessible
cargo run
```

## Verification

Expected output:

```text
Hello, KVM!
```

(Or whatever the payload prints).

## Troubleshooting

- **Error: Permission denied (os error 13)** -> `sudo setfacl -m u:$USER:rw /dev/kvm` or use `sudo`.
- **Error: No such file or directory (os error 2)** -> functionality requires Linux KVM.
