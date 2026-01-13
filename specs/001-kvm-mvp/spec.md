# Feature Specification: Initial KVM VMM Implementation (MVP)

**Feature Branch**: `001-kvm-mvp`
**Created**: 2026-01-14
**Status**: Draft
**Input**: User description: "基于 rust 手撸一个 kvm，最好站在巨人的肩膀上" (Hand-roll a KVM in Rust, standing on giants' shoulders)

## User Scenarios & Testing _(mandatory)_

### User Story 1 - Boot Real Mode "Hello World" (Priority: P1)

As a developer, I want the VMM to run a simple 16-bit real mode payload so that I can verify the basic KVM initialization and VCPU execution are working.

**Why this priority**: Conforms to Constitution Principle II (Minimal & Verifiable). Before attempting protected mode or long mode, we must prove we can run raw instructions.

**Independent Test**:

- Create a simple assembly file (`test.asm`) that writes characters to IO port 0x3F8 and halts.
- Run the VMM pointing to this binary.
- Verify "Hello" appears on stdout.

**Acceptance Scenarios**:

1. **Given** a compiled 16-bit flat binary with `outb` instructions, **When** I run `cargo run`, **Then** I see the string output on my terminal.
2. **Given** the guest executes `hlt`, **When** the VCPU exits, **Then** the host process terminates gracefully.

---

### Edge Cases

- **EC-001 - KVM Unavailable**: If `/dev/kvm` is missing or permissions denied, VMM must exit with a clear error message (e.g., "Failed to open /dev/kvm").
- **EC-002 - Invalid Payload**: If the payload file is missing or unreadable, tool must exit with "Payload not found".
- **EC-003 - Double Start**: If VCPU is run after HLT without reset, it should return error or exit.

## Requirements _(mandatory)_

### Functional Requirements

- **FR-001**: System MUST use `kvm-ioctls` crate to interact with `/dev/kvm`.
- **FR-002**: System MUST create a single KVM Virtual Machine instance.
- **FR-003**: System MUST create a single VCPU (CPU 0).
- **FR-004**: System MUST allocate and map guest physical memory (at least 4KB).
- **FR-005**: System MUST load a raw binary payload into guest memory at a fixed address (e.g., 0x1000).
- **FR-006**: System MUST initialize VCPU registers (CS, IP, RFLAGS) to start execution at the loaded address.
- **FR-007**: System MUST intercept `KVM_EXIT_IO` for port `0x3F8` and write the accompanying byte to the host's `stdout`.
- **FR-008**: System MUST intercept `KVM_EXIT_HLT` and terminate the VMM loop.

### Key Entities

- **Vmm**: The main coordinator struct holding the KVM instance and memory.
- **Vcpu**: Wrapper around the KVM VCPU file descriptor.
- **GuestMemory**: Abstraction for the mmap-ed memory region (likely using `vm-memory` crate per "Giant's Shoulders" principle).

## Success Criteria _(mandatory)_

### Measurable Outcomes

- **SC-001**: A `cargo run` command successfully compiles and executes user-space code.
- **SC-002**: Verification script runs `< 2 seconds` from start to "Hello World" output.
- **SC-003**: Zero "KVM ioctl failed" errors during standard execution flow.
- **SC-004**: Host process uses `< 50MB` RSS memory (minimal overhead).

## Assumptions

- User is running on Linux with `/dev/kvm` accessible (or on macOS with a KVM-compatible hypervisor wrapper if applicable, but user said "KVM", implying Linux or Linux-compat layer. User OS is Mac, but likely developing for Linux container/VM or using virtualization framework mapping. _Note: User context says OS is mac. "mas-kvm" might imply a learning project on Linux or cross-compilation. I will assume standard KVM API availability for this spec, as "kvm-ioctls" targets that._)
