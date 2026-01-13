# Research: KVM Real Mode Initialization

**Context**: Building a minimal VMM using `kvm-ioctls`. Need to ensure correct register setup for 16-bit Real Mode execution.

## Unknowns

### 1. KVM Real Mode Register Setup

- **Question**: What is the minimal set of `sregs` (Segment Registers) and `regs` (General Purpose Registers) needed to boot into 16-bit Real Mode and execute code at 0x1000?
- **Hypothesis**: CS.base=0, CS.selector=0, EIP=0x1000? Or CS.base=0x1000? KVM might require specific "unreal mode" flags or valid selectors even in real mode?
- **Action**: Search for "kvm-ioctls real mode example" or "KVM_SET_SREGS real mode".

## Decisions

### Technology Choices

- **Crate**: `kvm-ioctls` (Standard Rust wrapper for KVM).
- **Payload**: Raw binary (flat), not ELF, to keep loader simple.
