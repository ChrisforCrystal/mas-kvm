<!--
Sync Impact Report:
- Version change: 1.0.0 (Initial)
- Principles defined: Giant's Shoulders, Minimal & Verifiable, Rust Idiomatic & Safe, Documentation Driven
- Templates Status: ✅ All aligned (plan-template checks against constitution)
-->

# mas-kvm Constitution

<!-- Example: Spec Constitution, TaskFlow Constitution, etc. -->

## Core Principles

### I. Giant's Shoulders (Dependency-First)

Project Goal: "Hand-roll a KVM based on Rust, preferably standing on the shoulders of giants."
Prioritize using established, high-quality Rust crates (e.g., `kvm-ioctls`, `vmm-sys-util`, `virtio-drivers`, `vm-memory`) over re-implementing low-level primitives. Focus innovation and learning on the VMM orchestration logic, not the low-level glue code already solved by the ecosystem.

### II. Minimal & Verifiable (Iterative)

Build incrementally to manage complexity. Start with a minimal "Hello World" VM (Real Mode -> Protected Mode -> Long Mode) before adding complex devices (VirtIO).
Non-Negotiable: Verify each step (e.g., guest boots, register state is correct, serial output works) before moving to the next feature. Avoid "Big Bang" integration.

### III. Rust Idiomatic & Safe

Leverage Rust's safety guarantees. Encapsulate necessary `unsafe` code (KVM ioctls, raw pointers) within safe, ergonomic abstractions. Follow Rust API guidelines and Clippy recommendations.
Memory safety is a primary feature of this VMM; do not compromise it for shortcuts unless absolutely necessary and documented.

### IV. Documentation Driven

Since this is a learning-oriented project ("hand-roll"), document the _why_ and _how_ of virtualization concepts (KVM API mechanics, VirtIO spec details, paging structures) alongside the code.
Code comments and architectural docs should explain the "magic" for future reference.

## Governance

### Versioning & Compliance

- **Compliance**: All Implementation Plans must reference these principles in the "Constitution Check" gate.
- **Versioning**: Follow Semantic Versioning.
  - MAJOR: Change in core architectural approach or critical dependencies (e.g., switching from KVM to hypervisor-framework).
  - MINOR: Adding support for new device classes or guest OS types.
  - PATCH: Bug fixes and refactoring.
- **Amendment**: Amendments to this constitution (e.g., adding a "Performance" principle) require a sync with `plan-template.md`.

**Version**: 1.0.0 | **Ratified**: 2026-01-13 | **Last Amended**: 2026-01-13
