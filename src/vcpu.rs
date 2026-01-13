use kvm_ioctls::VcpuFd;

/// 对 KVM VcpuFd 的封装
/// 代表一个虚拟 CPU 核心
pub struct Vcpu {
    /// VCPU 的文件描述符
    fd: VcpuFd,
    /// CPU ID
    #[allow(dead_code)]
    id: u8,
}

impl Vcpu {
    /// 创建新的 Vcpu 包装器
    pub fn new(fd: VcpuFd, id: u8) -> self::Vcpu {
        Vcpu { fd, id }
    }

    /// 配置 VCPU 进入 16 位实模式 (Real Mode)
    /// `entry_addr`: 初始指令指针 (IP) 的值，即代码入口
    pub fn configure_real_mode(&self, entry_addr: u64) -> Result<(), kvm_ioctls::Error> {
        // 1. 获取当前的段寄存器 (Sregs)
        let mut sregs = self.fd.get_sregs()?;

        // 2. 配置段寄存器 (CS, DS, ES, SS, FS, GS)
        // 在实模式下，我们需要 flat memory model 的行为（尽管实模式是分段寻址）
        // CS * 16 + IP = 物理地址。
        // 这里设置 Base=0, Limit=0xffff, Selector=0。
        // 这意味着: 逻辑地址 0x0000:0x1000 = 物理地址 0x1000

        // CS (Code Segment) 代码段：存储当前执行的代码指令
        // 当 CPU 取指 (Fetch) 时，使用 CS 寄存器。
        sregs.cs.base = 0;
        sregs.cs.selector = 0;
        sregs.cs.limit = 0xffff;

        // DS (Data Segment) 数据段：存储程序使用的数据
        // 默认的数据访问操作（如 MOV AX, [0x1234]）使用 DS 寄存器。
        sregs.ds.base = 0;
        sregs.ds.selector = 0;
        sregs.ds.limit = 0xffff;

        // ES (Extra Segment) 附加段：额外的数据段
        // 常用于串操作指令（如 MOVSB, STOSB 等）的目的地段。
        sregs.es.base = 0;
        sregs.es.selector = 0;
        sregs.es.limit = 0xffff;

        // SS (Stack Segment) 堆栈段：存储程序的栈空间
        // 所有的栈操作（如 PUSH, POP, CALL, RET）都使用 SS 寄存器。
        // SP (Stack Pointer) 指针是相对于 SS 的偏移。
        sregs.ss.base = 0;
        sregs.ss.selector = 0;
        sregs.ss.limit = 0xffff;

        // FS (F Segment) & GS (G Segment)：更多附加数据段
        // 现代操作系统常用于存储线程局部存储 (TLS) 或内核数据结构，
        // 但在实模式下主要作为普通的额外数据段备用。
        sregs.fs.base = 0;
        sregs.fs.selector = 0;
        sregs.fs.limit = 0xffff;

        sregs.gs.base = 0;
        sregs.gs.selector = 0;
        sregs.gs.limit = 0xffff;

        // 应用段寄存器设置
        self.fd.set_sregs(&sregs)?;

        // 3. 配置通用寄存器 (Regs)
        let mut regs = self.fd.get_regs()?;
        // RFLAGS: 第 1 位必须总是为 1 (x86 架构规定 reserved bit)
        // bit 1 = 1 (Required)
        regs.rflags = 0x2;
        // Instruction Pointer: 设置指令入口点 (例如 0x1000)
        regs.rip = entry_addr;

        // 应用寄存器设置
        self.fd.set_regs(&regs)?;

        Ok(())
    }

    /// 运行 VCPU 主循环
    pub fn run(&self) -> Result<(), kvm_ioctls::Error> {
        loop {
            // self.fd.run() 会陷入内核运行 Guest，直到发生 VM Exit (退出到用户态)
            // 这是一个阻塞调用
            match self.fd.run() {
                // KVM_EXIT_IO: 客户机执行了 in/out 指令
                Ok(kvm_ioctls::VcpuExit::IoOut(port, data)) => {
                    // 我们约定 Payload 向端口 0x3f8 输出字符 (类似串口行为)
                    if port == 0x3f8 {
                        // 尝试将数据转换为字符串并打印到 Host 的标准输出
                        if let Ok(s) = std::str::from_utf8(data) {
                            print!("{}", s);
                        } else {
                            // 非 UTF-8 数据则逐个字节打印
                            for &b in data {
                                print!("{}", b as char);
                            }
                        }
                        // 强制刷新 stdout 确保字符立刻显示出来（因为 print! 通常是行缓冲的）
                        use std::io::Write;
                        let _ = std::io::stdout().flush();
                    }
                }
                // KVM_EXIT_HLT: 客户机执行了 hlt 指令
                Ok(kvm_ioctls::VcpuExit::Hlt) => {
                    println!("\nKVM_EXIT_HLT triggered. VCPU halted.");
                    break; // 退出循环，结束 VMM 运行
                }
                // 其他未处理的退出原因 (如 MMIO, Shutdown 等)
                Ok(exit_reason) => {
                    eprintln!("Unhandled exit reason: {:?}", exit_reason);
                    break; // 为了安全，遇到未知退出直接停止
                }
                Err(e) => {
                    eprintln!("VCPU run error: {:?}", e);
                    return Err(e);
                }
            }
        }
        Ok(())
    }
}
