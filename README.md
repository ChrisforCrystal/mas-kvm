# Mas KVM (Mini-VMM)

这是一个基于 Rust 和 KVM (Kernel-based Virtual Machine) 构建的极简虚拟机监控器 (VMM)。
它的目标是演示如何从零开始利用 Linux KVM API 启动一个运行 16 位实模式 (Real Mode) 代码的虚拟机。

## 功能

- **创建 VM**: 使用 `/dev/kvm` 接口创建虚拟机实例。
- **内存管理**: 分配并注册 1MB 的客户机物理内存。
- **Payload 加载**: 加载 16 位二进制文件到内存 `0x1000` 处。
- **实模式配置**: 手动配置 CPU 寄存器 (CS, DS, IP, RFLAGS) 以进入 x86 实模式。
- **IO 拦截**: 实现了对端口 `0x3f8` 的输出拦截，模拟串口打印。

## 架构

本项目实现了一个简单的 **Type-2 Hypervisor**：Rust 程序作为用户态控制进程，与 Linux 内核 KVM 模块交互。

```mermaid
graph TD
    subgraph Host_User_Space [Host User Space (Rust App)]
        Main[main.rs] -->|Create| VMM[Vmm Struct]
        VMM -->|1. Open| DevKVM[/dev/kvm]
        VMM -->|2. Mmap| RAM[Guest Memory (1MB)]
        VMM -->|3. Load| Payload[test.bin]
        VMM -->|4. Create| VCPU[Vcpu Struct]
        VCPU -->|5. Run Loop| KVM_RUN[KVM_RUN ioctl]
    end

    subgraph Host_Kernel [Linux Kernel]
        DevKVM --> KVM_Mod[KVM Module]
        KVM_Mod -->|Hardware Virtualization| CPU_VT[CPU VT-x/AMD-V]
    end

    subgraph Guest_Hardware [Guest Machine]
        GuestRAM[Guest Physical Memory]
        GuestCPU[Guest CPU (Real Mode)]
    end

    VMM -.->|Register| GuestRAM
    VCPU -.->|Control| GuestCPU
    KVM_RUN -- "VM Exit (IO/Hlt)" --> Main
```

### 核心流程

1.  **初始化**: 打开 `/dev/kvm`，创建 VM 实例。
2.  **内存**: 申请宿主机内存 (`mmap`)，通过 KVM API 映射为 Guest 的物理内存 (GPA 0x0)。
3.  **VCPU**: 创建虚拟 CPU，并初始化**实模式 (Real Mode)** 寄存器状态 (CS=0, IP=0x1000)。
4.  **运行**: 进入 `KVM_RUN` 循环，CPU 硬件执行 Guest 代码。
5.  **退出**: 遇到 IO 操作或 HLT 指令时，CPU 退出到 Host 用户态，由 Rust 程序处理。

## 环境要求 (重要!)

⚠️ **本必须运行在 x86_64 (Intel/AMD) 架构的 Linux 系统上**。

- **原因**: 本项目依赖 KVM 硬件虚拟化，且代码中硬编码了 x86 的寄存器配置 (CS, DS 等)。
- **不兼容**: 它**无法**在 Apple Silicon (M1/M2/M3) Mac 上运行，即使使用各路 Linux 虚拟机也不行（因为那是 ARM 架构）。

## 开发与运行

### 1. 准备环境

确保你已安装 Rust 工具链和 NASM 汇编编译器。

```bash
sudo apt install nasm  # Debian/Ubuntu
# 或
sudo yum install nasm  # CentOS/RHEL
```

### 2. 编译测试 Payload

```bash
nasm -f bin tests/test.asm -o tests/test.bin
```

### 3. 运行 VMM

```bash
cargo run -- tests/test.bin
```

如果遇到权限错误 (Permission denied)，请确保你有权访问 `/dev/kvm`，或者使用 `sudo`：

```bash
sudo -E cargo run -- tests/test.bin
```

## 预期输出

```text
Initializing KVM VMM...
Configuring memory (1MB)...
Loading payload from tests/test.bin...
Creating VCPU...
Configuring Real Mode (CS=0, IP=0x1000)...
Starting VCPU...
Hello               <-- Payload 成功运行并打印
KVM_EXIT_HLT triggered. VCPU halted.
VMM Exited Successfully.
```

## 项目结构

- `src/main.rs`: 程序入口，负责流程编排。
- `src/vmm.rs`: VMM 核心逻辑，管理 VM、内存和 Payload 加载。
- `src/vcpu.rs`: VCPU 逻辑，负责寄存器配置和运行循环。
- `tests/test.asm`: 一个打印 "Hello" 的简单的 16 位汇编程序。
