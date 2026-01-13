# Tasks: Initial KVM VMM (MVP)

**Input**: Design documents from `/specs/001-kvm-mvp/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Tests are OPTIONAL - only include them if explicitly requested in the feature specification.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Create project structure per implementation plan (src/vmm.rs, src/vcpu.rs)
- [x] T002 Initialize Rust project with `kvm-ioctls` and `vmm-sys-util` dependencies in Cargo.toml
- [ ] T003 Create `tests/test.asm` and compile it to `test.bin` (using nasm/make) for verification

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T004 Define `Vmm` struct and `GuestMemoryMmap` integration in src/vmm.rs
- [x] T005 Define `Vcpu` struct wrapper in src/vcpu.rs
- [x] T006 [P] Implement `Vmm::new` to open `/dev/kvm` and create VM fd in src/vmm.rs
- [x] T007 [P] Implement `Vmm::create_vcpu` to initialize `Vcpu` struct in src/vmm.rs

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Boot Real Mode "Hello World" (Priority: P1) 🎯 MVP

**Goal**: As a developer, I want the VMM to run a simple 16-bit real mode payload so that I can verify the basic KVM initialization and VCPU execution are working.

**Independent Test**: Run `cargo run` with `test.bin` and observe "Hello" string on stdout.

### Implementation for User Story 1

- [x] T008 [US1] Implement guest memory allocation (1MB) and mapping in src/vmm.rs
- [x] T009 [US1] Implement payload loading logic (read file to 0x1000) in src/vmm.rs
- [x] T010 [US1] Implement real mode register initialization (CS=0, IP=0x1000) in src/vcpu.rs
- [x] T011 [US1] Implement VCPU run loop and Exit handling (IO 0x3F8, HLT) in src/vcpu.rs
- [x] T012 [US1] Wire up `main` to create VMM, load payload, and run VCPU in src/main.rs
- [x] T013 [US1] Add error handling for KVM ioctls failures in src/vmm.rs and src/vcpu.rs
- [ ] T014 [US1] Run verification steps (compile & run) - **SKIPPED: Arch Mismatch**
- [ ] T015 [Polish] Verify Guest Memory Cleanup - **SKIPPED: Arch Mismatch**

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently

**User Story 1 Status**: Implemented & Documented (Verification Skipped due to ARM64 host).

---

## Phase 4: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T014 Run quickstart.md validation (verify on Linux/Lima)
- [ ] T015 Verify memory cleanup (RAII handles mostly)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories

### Within Each User Story

- Models before services
- Core implementation before integration
- Story complete before moving to next priority

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel (within Phase 2)
- T006 (VM creation) and T007 (VCPU creation logic) are relatively independent until integrated

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready
