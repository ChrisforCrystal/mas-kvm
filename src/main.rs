mod vcpu;
mod vmm;

use std::env;
use std::process;
use vmm::Vmm;

fn main() {
    // 获取命令行参数
    // 例如: cargo run -- tests/test.bin
    let args: Vec<String> = env::args().collect();

    // 检查参数数量，如果不正确（需要提供 test.bin 路径），打印用法并退出
    if args.len() != 2 {
        eprintln!("Usage: {} <payload_path>", args[0]);
        process::exit(1);
    }
    // payload_path: 这是我们想让虚拟机运行的“软件”或“操作系统”内核。
    // 在这个 MVP 中，它只是一个简单的 16 位二进制文件 (tests/test.bin)。
    // VMM 会把它读入内存，让虚拟 CPU 去执行它。
    let payload_path = &args[1];

    println!("Initializing KVM VMM...");
    // 1. 初始化 VMM
    // 这一步会打开 /dev/kvm 设备文件。
    // /dev/kvm 是 Linux 内核暴露给用户态的接口，它是虚拟化的总开关。
    // 通过它，我们可以向内核发送 ioctl 指令，请求创建虚拟机、创建 VCPU 等硬件加速操作。
    let mut vmm = match Vmm::new() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Failed to create VMM: {:?}", e);
            process::exit(1);
        }
    };

    println!("Configuring memory (1MB)...");
    // 2. 配置内存
    // 分配 1MB 的宿主机内存，并通过 KVM_SET_USER_MEMORY_REGION 注册给 KVM
    // 1MB 内存对于 16 位实模式来说已经足够大了（实模式只有 1MB 寻址空间）
    if let Err(e) = vmm.configure_memory(0x100000) {
        eprintln!("Failed to configure memory: {:?}", e);
        process::exit(1);
    }

    println!("Loading payload from {}...", payload_path);
    // 3. 加载 Payload
    // 读取用户指定的 test.bin 文件，并写入到客户机物理内存的 0x1000 位置
    // 0x1000 是我们要跳转的入口地址
    if let Err(e) = vmm.load_payload(payload_path, 0x1000) {
        eprintln!("Failed to load payload: {:?}", e);
        process::exit(1);
    }

    println!("Creating VCPU...");
    // 4. 创建 VCPU
    // 调用 KVM_CREATE_VCPU 创建 ID 为 0 的虚拟 CPU
    // 此时 VCPU 还是初始状态，需要进一步配置寄存器才能运行
    if let Err(e) = vmm.create_vcpu(0) {
        eprintln!("Failed to create VCPU: {:?}", e);
        process::exit(1);
    }

    println!("Configuring Real Mode (CS=0, IP=0x1000)...");
    // 5. 配置实模式寄存器
    // KVM VCPU 创建后默认状态可能不完全符合标准的 x86 实模式启动状态。
    // 我们需要手动设置：
    // - CS:IP 指向我们的代码入口 (0x0000:0x1000)
    // - 段寄存器 (CS, DS, ES, SS...) 的 Base=0, Limit=0xFFFF 等属性
    // - RFLAGS 标志位
    if let Err(e) = vmm.configure_vcpu(0x1000) {
        eprintln!("Failed to configure VCPU registers: {:?}", e);
        process::exit(1);
    }

    println!("Starting VCPU...");
    // 6. 运行 VCPU
    // 进入 KVM_RUN ioctl 循环，CPU 开始执行客户机代码。
    // 当发生 IO 操作 (outb 0x3f8) 或 HLT 指令时，会退出到用户态，由我们处理。
    if let Err(e) = vmm.run() {
        eprintln!("VMM execution failed: {:?}", e);
        process::exit(1);
    }

    println!("VMM Exited Successfully.");
}
