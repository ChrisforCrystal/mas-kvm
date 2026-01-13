use crate::vcpu::Vcpu;
use kvm_bindings::kvm_userspace_memory_region;
use kvm_ioctls::{Kvm, VmFd};
use vm_memory::{GuestAddress, GuestMemory, GuestMemoryMmap};

/// VMM (Virtual Machine Monitor) 核心结构体
/// 负责管理 VM 的生命周期，包括 KVM 句柄、内存和 VCPU
pub struct Vmm {
    /// VM 文件描述符，用于执行 KVM ioctls (例如创建 VCPU，设置内存区域)
    vm_fd: VmFd,
    /// KVM 系统级句柄 (虽然这里暂时没怎么用到，但通常需要保留以防后续扩展)
    #[allow(dead_code)]
    kvm: Kvm,
    /// 客户机物理内存的抽象 (使用 mmap 映射的宿主机内存)
    memory: Option<GuestMemoryMmap>,
    /// 虚拟 CPU 实例 (目前是单核)
    #[allow(dead_code)]
    vcpu: Option<Vcpu>,
}

impl Vmm {
    /// 创建一个新的 VMM 实例
    pub fn new() -> Result<Self, kvm_ioctls::Error> {
        // 1. 打开 /dev/kvm 设备
        let kvm = Kvm::new()?;
        // 2. 创建 VM 实例 (KVM_CREATE_VM ioctl)
        // 这会返回一个关联到该 VM 的文件描述符
        let vm_fd = kvm.create_vm()?;

        Ok(Vmm {
            vm_fd,
            kvm,
            memory: None,
            vcpu: None,
        })
    }

    /// 创建一个 VCPU
    /// `id`: CPU 核心 ID，通常从 0 开始
    pub fn create_vcpu(&mut self, id: u8) -> Result<(), kvm_ioctls::Error> {
        // 调用 KVM ioctl 创建 VCPU 文件描述符
        // KVM 会为这个 VCPU 初始化内核数据结构
        // KVM API 要求 id 为 u64，所以我们需要转换一下
        let vcpu_fd = self.vm_fd.create_vcpu(id as u64)?;
        // 将其封装到我们的 Vcpu 结构体中
        let vcpu = Vcpu::new(vcpu_fd, id);
        self.vcpu = Some(vcpu);
        Ok(())
    }

    /// 配置客户机内存
    /// `size`: 内存大小 (字节)
    pub fn configure_memory(&mut self, size: u64) -> Result<(), Box<dyn std::error::Error>> {
        // 使用 vm-memory crate 分配匿名内存映射 (Anonymous Mmap)
        // 这里创建了一个起始地址为 0，长度为 size 的内存区域
        let mem = GuestMemoryMmap::from_ranges(&[(GuestAddress(0), size as usize)])?;

        // 我们需要将这段分配好的用户态内存 (userspace) 注册给 KVM，
        // 告诉 KVM 这段内存对应 Guest 的物理地址 (guest_phys_addr)
        for (index, region) in mem.iter().enumerate() {
            let memory_region = kvm_userspace_memory_region {
                slot: index as u32,                     // 内存槽位 ID，不同的区域用不同 slot
                guest_phys_addr: region.start_addr().0, // Guest 看到的物理地址
                memory_size: region.len() as u64,       // 大小
                userspace_addr: region.as_ptr() as u64, // Host 上的虚拟地址 (HVA)
                flags: 0,                               // 可以在这里设置只读等标志
            };

            // unsafe: 这里调用 set_user_memory_region 需要保证 userspace_addr 有效
            // 因为 mem (GuestMemoryMmap) 拥有这段内存并一直存活在 self.memory 中，所以是安全的
            unsafe { self.vm_fd.set_user_memory_region(memory_region)? };
        }

        self.memory = Some(mem);
        Ok(())
    }

    /// 加载二进制 Payload 到客户机内存
    /// `path`: 主机上的文件路径
    /// `load_addr`: 客户机物理内存加载地址 (GPA)
    pub fn load_payload(
        &self,
        path: &str,
        load_addr: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use std::fs::File;
        use std::io::Read;
        use vm_memory::Bytes; // 引入 Bytes trait 以便使用 write_slice

        let mut file = File::open(path)?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;

        // 将文件内容写入到指定的 Guest 物理地址
        // 如果内存未初始化，这里什么都不做 (或者应该返回错误)
        if let Some(memory) = &self.memory {
            memory.write_slice(&buffer, GuestAddress(load_addr))?;
        }

        Ok(())
    }

    /// 辅助函数：配置 VCPU 进入实模式
    /// 代理调用 Vcpu::configure_real_mode
    pub fn configure_vcpu(&self, entry_addr: u64) -> Result<(), kvm_ioctls::Error> {
        if let Some(vcpu) = &self.vcpu {
            vcpu.configure_real_mode(entry_addr)?;
        }
        Ok(())
    }

    /// 运行 VMM (实际是运行 VCPU 循环)
    pub fn run(&self) -> Result<(), kvm_ioctls::Error> {
        if let Some(vcpu) = &self.vcpu {
            vcpu.run()?;
        } else {
            eprintln!("VCPU not initialized");
        }
        Ok(())
    }
}
