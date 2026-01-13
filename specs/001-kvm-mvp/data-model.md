# Data Model: KVM MVP

## Core Structs

### Vmm

Coordinator for the Virtual Machine lifecycle.

```rust
struct Vmm {
    vm_fd: kvm_ioctls::VmFd,
    memory: vm_memory::GuestMemoryMmap,
    vcpu: Vcpu, // Single CPU for MVP
}
```

### Vcpu

Wrapper around KVM VCPU file descriptor.

```rust
struct Vcpu {
    fd: kvm_ioctls::VcpuFd,
    id: u8,
}
```

## Memory Layout

- **Guest RAM**: 1 page (4KB) minimum, likely 1MB to simulate real mode low memory.
- **Load Address**: `0x1000` (Arbitrary entry point).
- **Stack**: Not explicitly needed for simple "outb" payload, but good to ensure SS:SP valid if guest uses stack.

## Constants

- `GUEST_MEMORY_SIZE`: 0x100000 (1MB)
- `ENTRY_POINT`: 0x1000
