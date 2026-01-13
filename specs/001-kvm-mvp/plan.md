# Implementation Plan: Initial KVM VMM (MVP)

**Branch**: `001-kvm-mvp` | **Date**: 2026-01-14 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-kvm-mvp/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Implement a minimal KVM VMM that boots a 16-bit Real Mode "Hello World" payload. Uses `kvm-ioctls` to interface with the Linux KVM API, creating a single VM and VCPU, mapping memory, and handling IO/HLT exits.

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: Rust 2021 (Stable)
**Primary Dependencies**: `kvm-ioctls`, `vmm-sys-util`, `libc`
**Storage**: N/A (In-memory guest RAM)
**Testing**: `cargo test` (unit), `cargo run` (manual verification)
**Target Platform**: Linux (x86_64) with `/dev/kvm` access
**Project Type**: Single binary (VMM)
**Performance Goals**: N/A (MVP functionality focus)
**Constraints**: Minimal dependencies outside of KVM ecosystem. Must run on Linux KVM.
**Scale/Scope**: Single Guest, Single VCPU, Real Mode only.

## Constitution Check

_GATE: Must pass before Phase 0 research. Re-check after Phase 1 design._

- **Giant's Shoulders**: PASS (Using `kvm-ioctls`).
- **Minimal & Verifiable**: PASS (Targeting Hello World in Real Mode first).
- **Rust Idiomatic & Safe**: PASS (Will use idiomatic Rust wrappers).
- **Documentation Driven**: PASS (Will document KVM/real mode details).

## Project Structure

### Documentation (this feature)

```text
specs/001-kvm-mvp/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output (how to run)
└── contracts/           # N/A
```

### Source Code (repository root)

```text
src/
├── main.rs       # Entry point, argument parsing
├── vmm.rs        # Vmm struct, VM creation, memory mapping
└── vcpu.rs       # Vcpu struct, register setup, run loop

tests/
├── integration_test.rs # Verification using real /dev/kvm
```

**Structure Decision**: Single binary crate with modules for `vmm` and `vcpu` to keep it simple and aligned with "Real Mode Hello World" scope.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
| --------- | ---------- | ------------------------------------ |
| N/A       |            |                                      |
