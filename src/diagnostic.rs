use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PcInfo {
    pub os_caption: Option<String>,
    pub os_version: Option<String>,
    pub build: Option<u32>,
    pub display_version: Option<String>,
    pub edition: Option<String>,
    pub arch: Option<String>,
    pub cpu: Option<String>,
    pub cores: Option<u32>,
    pub logical_processors: Option<u32>,
    pub ram_gb: Option<f64>,
    pub gpu: Option<String>,
    pub gpu_driver: Option<String>,
    pub disk_free_gb: Option<f64>,
    pub virtualization_firmware: Option<bool>,
    pub hypervisor_present: Option<bool>,
    pub whpx_feature: Option<String>,
    pub vmp_feature: Option<String>,
    pub hyperv_feature: Option<String>,
    pub whv_dll: Option<bool>,
    #[serde(skip)]
    pub whpx_probe: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Ok,
    Warn,
    Fail,
    Unknown,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Ok => "LISTO",
            Status::Warn => "REVISAR",
            Status::Fail => "BLOQUEO",
            Status::Unknown => "SIN DATO",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Check {
    pub name: &'static str,
    pub status: Status,
    pub detail: String,
}

pub fn windows_support(build: u32) -> (Status, &'static str) {
    match build {
        22000..=u32::MAX => (Status::Ok, "Windows 11: dentro del objetivo soportado."),
        19045..=21999 => (Status::Ok, "Windows 10 22H2: dentro del objetivo soportado."),
        19041..=19044 => (
            Status::Warn,
            "Windows 10 anterior a 22H2: experimental; se recomienda actualizar a 22H2.",
        ),
        10240..=19040 => (
            Status::Fail,
            "Windows 10 demasiado antiguo para la base inicial; actualiza a 22H2 o Windows 11.",
        ),
        _ => (Status::Fail, "No es Windows 10/11 compatible con el objetivo."),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerformanceProfile {
    pub name: &'static str,
    pub guest_ram_mb: u32,
    pub vcpus: u32,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
    pub graphics: &'static str,
}

pub fn recommended_profile(info: &PcInfo) -> PerformanceProfile {
    let ram = info.ram_gb.unwrap_or(0.0);
    let cores = info.cores.unwrap_or(0);
    if ram >= 16.0 && cores >= 4 {
        PerformanceProfile {
            name: "Potente",
            guest_ram_mb: 6144,
            vcpus: cores.min(6),
            width: 1920,
            height: 1080,
            target_fps: 60,
            graphics: "alta según el juego",
        }
    } else if ram >= 8.0 && cores >= 4 {
        PerformanceProfile {
            name: "Equilibrado",
            guest_ram_mb: 4096,
            vcpus: 4,
            width: 1600,
            height: 900,
            target_fps: 60,
            graphics: "media",
        }
    } else {
        // Perfil del PC de referencia: 4 GB de RAM y CPU de 2 núcleos.
        // Android recibe 1,5 GB para dejar aire a Windows; la meta inicial
        // es 720p/30 FPS con gráficos suaves, no 1080p/60.
        PerformanceProfile {
            name: "Esencial",
            guest_ram_mb: 1536,
            vcpus: 2,
            width: 1280,
            height: 720,
            target_fps: 30,
            graphics: "suave",
        }
    }
}

pub fn evaluate(info: &PcInfo) -> Vec<Check> {
    let mut checks = Vec::new();

    let (status, detail) = match info.build {
        Some(build) => {
            let (status, text) = windows_support(build);
            (status, format!("Build {build}. {text}"))
        }
        None => (Status::Unknown, "No se pudo leer la compilación de Windows.".into()),
    };
    checks.push(Check { name: "Windows 10 en adelante", status, detail });

    let arch = info.arch.clone().unwrap_or_default();
    let arch_ok = arch.contains("64") || arch.eq_ignore_ascii_case("AMD64") || arch.eq_ignore_ascii_case("x86_64");
    checks.push(Check {
        name: "Arquitectura x64",
        status: if arch.is_empty() { Status::Unknown } else if arch_ok { Status::Ok } else { Status::Fail },
        detail: if arch.is_empty() { "No se pudo leer la arquitectura.".into() } else { arch },
    });

    let virt = info.virtualization_firmware.unwrap_or(false) || info.hypervisor_present.unwrap_or(false);
    checks.push(Check {
        name: "Virtualización CPU",
        status: if virt { Status::Ok } else if info.virtualization_firmware.is_none() && info.hypervisor_present.is_none() { Status::Unknown } else { Status::Fail },
        detail: if virt {
            "Virtualización activa o hipervisor ya presente.".into()
        } else {
            "Activa Intel VT-x o AMD-V/SVM en BIOS/UEFI.".into()
        },
    });

    let whpx = info.whpx_feature.clone().unwrap_or_default();
    let whpx_on = whpx.eq_ignore_ascii_case("Enabled");
    let probe = info.whpx_probe.clone().unwrap_or_default();
    checks.push(Check {
        name: "Windows Hypervisor Platform (WHPX)",
        status: if probe == "present" || whpx_on {
            Status::Ok
        } else if probe.starts_with("absent") || !whpx.is_empty() {
            Status::Warn
        } else {
            Status::Unknown
        },
        detail: if probe == "present" {
            "WHPX responde de verdad: WinHvPlatform.dll cargó y el hipervisor está presente.".into()
        } else if probe.starts_with("absent") {
            "WHPX no responde todavía. Activa «Windows Hypervisor Platform» en Características de Windows y reinicia.".into()
        } else if whpx_on {
            "WHPX está activada.".into()
        } else if whpx.is_empty() {
            "No se pudo confirmar; se verificará al instalar el motor.".into()
        } else {
            format!("Estado: {whpx}. Activa «Windows Hypervisor Platform» en Características de Windows y reinicia.")
        },
    });

    let ram = info.ram_gb.unwrap_or(0.0);
    let profile = recommended_profile(info);
    checks.push(Check {
        name: "Memoria RAM",
        status: if ram >= 16.0 {
            Status::Ok
        } else if ram >= 3.5 {
            Status::Warn
        } else if ram > 0.0 {
            Status::Fail
        } else {
            Status::Unknown
        },
        detail: if ram > 0.0 {
            format!(
                "{ram:.1} GB. Perfil {}: Android usará {} MB, {} vCPU, {}x{} a {} FPS objetivo y gráficos {}.",
                profile.name,
                profile.guest_ram_mb,
                profile.vcpus,
                profile.width,
                profile.height,
                profile.target_fps,
                profile.graphics
            )
        } else {
            "No se pudo leer la RAM.".into()
        },
    });

    let cores = info.cores.unwrap_or(0);
    checks.push(Check {
        name: "Procesador",
        status: if cores >= 4 { Status::Ok } else if cores > 0 { Status::Warn } else { Status::Unknown },
        detail: format!(
            "{} · {} núcleos físicos",
            info.cpu.clone().unwrap_or_else(|| "CPU no detectada".into()),
            cores
        ),
    });

    checks.push(Check {
        name: "Tarjeta gráfica",
        status: if info.gpu.is_some() { Status::Ok } else { Status::Unknown },
        detail: match (&info.gpu, &info.gpu_driver) {
            (Some(gpu), Some(driver)) => format!("{gpu} · controlador {driver}"),
            (Some(gpu), None) => gpu.clone(),
            _ => "No se pudo leer la GPU.".into(),
        },
    });

    let disk = info.disk_free_gb.unwrap_or(0.0);
    checks.push(Check {
        name: "Espacio libre en C:",
        status: if disk >= 40.0 { Status::Ok } else if disk >= 20.0 { Status::Warn } else if disk > 0.0 { Status::Fail } else { Status::Unknown },
        detail: if disk > 0.0 { format!("{disk:.1} GB libres. Mínimo 20 GB; recomendado 40 GB.") } else { "No se pudo leer el disco.".into() },
    });

    checks
}

pub fn report_text(info: &PcInfo, checks: &[Check]) -> String {
    let mut out = String::new();
    out.push_str("Android PC Gaming v0.2.1 — Diagnóstico Windows 10+\n");
    out.push_str("Base limpia. Todavía no incluye Android; comprueba si el PC puede entrar al proyecto.\n\n");
    out.push_str(&format!(
        "Windows: {} {} {} ({})\n",
        info.os_caption.clone().unwrap_or_else(|| "desconocido".into()),
        info.display_version.clone().unwrap_or_default(),
        info.build.map(|b| format!("build {b}")).unwrap_or_default(),
        info.edition.clone().unwrap_or_else(|| "edición desconocida".into())
    ));
    out.push_str(&format!("CPU: {}\n", info.cpu.clone().unwrap_or_else(|| "desconocida".into())));
    out.push_str(&format!("RAM: {:.1} GB\n", info.ram_gb.unwrap_or(0.0)));
    out.push_str(&format!("GPU: {}\n", info.gpu.clone().unwrap_or_else(|| "desconocida".into())));
    out.push_str(&format!("Disco libre C:: {:.1} GB\n", info.disk_free_gb.unwrap_or(0.0)));
    let profile = recommended_profile(info);
    out.push_str(&format!(
        "Perfil recomendado: {} · Android {} MB RAM · {} vCPU · {}x{} · {} FPS objetivo · gráficos {}\n\n",
        profile.name,
        profile.guest_ram_mb,
        profile.vcpus,
        profile.width,
        profile.height,
        profile.target_fps,
        profile.graphics
    ));
    for check in checks {
        out.push_str(&format!("[{}] {} — {}\n", check.status.label(), check.name, check.detail));
    }
    out.push_str("\nSin telemetría. Este informe solo se guarda donde tú elijas.\n");
    out
}

#[cfg(target_os = "windows")]
pub fn collect_pc_info() -> Result<PcInfo, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$os=Get-CimInstance Win32_OperatingSystem
$cs=Get-CimInstance Win32_ComputerSystem
$cpu=Get-CimInstance Win32_Processor | Select-Object -First 1
$gpu=Get-CimInstance Win32_VideoController | Sort-Object AdapterRAM -Descending | Select-Object -First 1
$disk=Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='C:'"
$reg=Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
function FeatureState($name){ try { (Get-WindowsOptionalFeature -Online -FeatureName $name).State.ToString() } catch { $null } }
[ordered]@{
 os_caption=$os.Caption
 os_version=$os.Version
 build=[int]$reg.CurrentBuildNumber
 display_version=$reg.DisplayVersion
 edition=$reg.EditionID
 arch=$os.OSArchitecture
 cpu=$cpu.Name
 cores=[int]$cpu.NumberOfCores
 logical_processors=[int]$cpu.NumberOfLogicalProcessors
 ram_gb=[math]::Round($cs.TotalPhysicalMemory/1GB,1)
 gpu=$gpu.Name
 gpu_driver=$gpu.DriverVersion
 disk_free_gb=[math]::Round($disk.FreeSpace/1GB,1)
 virtualization_firmware=[bool]$cpu.VirtualizationFirmwareEnabled
 hypervisor_present=[bool]$cs.HypervisorPresent
 whpx_feature=(FeatureState 'HypervisorPlatform')
 vmp_feature=(FeatureState 'VirtualMachinePlatform')
 hyperv_feature=(FeatureState 'Microsoft-Hyper-V-All')
 whv_dll=(Test-Path "$env:SystemRoot\System32\WinHvPlatform.dll")
} | ConvertTo-Json -Compress
"#;
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("No se pudo ejecutar PowerShell: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "PowerShell devolvió un error: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut info: PcInfo =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("Informe no válido: {e}"))?;
    info.whpx_probe = Some(probe_whpx());
    Ok(info)
}

/// Sonda real de WHPX sin permisos de administrador: carga
/// WinHvPlatform.dll y pregunta WHvCapabilityCodeHypervisorPresent (0),
/// igual que hace el emulador de Android. Devuelve "present" o
/// "absent:<motivo>".
#[cfg(target_os = "windows")]
fn probe_whpx() -> String {
    use std::ffi::{c_char, c_void};
    type HModule = *mut c_void;
    type WhvGetCapability = unsafe extern "system" fn(u32, *mut c_void, u32, *mut u32) -> i32;
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> HModule;
        fn GetProcAddress(module: HModule, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: HModule) -> i32;
    }
    unsafe {
        let dll: Vec<u16> = "WinHvPlatform.dll\0".encode_utf16().collect();
        let module = LoadLibraryW(dll.as_ptr());
        if module.is_null() {
            return "absent:dll".into();
        }
        let proc = GetProcAddress(module, c"WHvGetCapability".as_ptr());
        if proc.is_null() {
            FreeLibrary(module);
            return "absent:proc".into();
        }
        let get_capability: WhvGetCapability = std::mem::transmute(proc);
        let mut present: i32 = 0;
        let mut written: u32 = 0;
        let hr = get_capability(
            0,
            &mut present as *mut i32 as *mut c_void,
            4,
            &mut written,
        );
        FreeLibrary(module);
        if hr == 0 && present != 0 {
            "present".into()
        } else {
            format!("absent:hr={hr:#010x},present={present}")
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn collect_pc_info() -> Result<PcInfo, String> {
    Err("Este diagnóstico se ejecuta en Windows 10 o Windows 11.".into())
}

/// Primera prueba del motor: crea una partición WHPX real con 2 vCPU,
/// la arranca en el hipervisor y la borra. No ejecuta Android todavía;
/// demuestra que el PC puede crear la máquina virtual del proyecto.
#[cfg(target_os = "windows")]
pub fn test_engine() -> String {
    use std::ffi::{c_char, c_void};
    type Handle = *mut c_void;
    type CreatePartition = unsafe extern "system" fn(*mut Handle) -> i32;
    type SetProperty = unsafe extern "system" fn(Handle, u32, *const c_void, u32) -> i32;
    type SetupPartition = unsafe extern "system" fn(Handle) -> i32;
    type CreateVp = unsafe extern "system" fn(Handle, u32, u32) -> i32;
    type DeleteVp = unsafe extern "system" fn(Handle, u32) -> i32;
    type DeletePartition = unsafe extern "system" fn(Handle) -> i32;
    type MapGpa = unsafe extern "system" fn(Handle, *mut c_void, u64, u64, u32) -> i32;
    type UnmapGpa = unsafe extern "system" fn(Handle, u64, u64) -> i32;
    type SetRegisters =
        unsafe extern "system" fn(Handle, u32, *const u32, u32, *const u8) -> i32;
    type RunVp = unsafe extern "system" fn(Handle, u32, *mut u8, u32) -> i32;
    type CancelVp = unsafe extern "system" fn(Handle, u32) -> i32;
    type RequestInterrupt =
        unsafe extern "system" fn(Handle, *const u8, u32) -> i32;
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> Handle;
        fn GetProcAddress(module: Handle, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: Handle) -> i32;
        fn VirtualAlloc(address: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
        fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
    }
    unsafe {
        let dll: Vec<u16> = "WinHvPlatform.dll\0".encode_utf16().collect();
        let module = LoadLibraryW(dll.as_ptr());
        if module.is_null() {
            return "Motor no disponible: WinHvPlatform.dll no cargó. Activa WHPX y reinicia.".into();
        }
        macro_rules! proc {
            ($name:literal, $ty:ty) => {{
                let p = GetProcAddress(module, $name.as_ptr());
                if p.is_null() {
                    FreeLibrary(module);
                    return format!("Motor no disponible: falta {} en WHPX.", stringify!($name));
                }
                std::mem::transmute::<*mut c_void, $ty>(p)
            }};
        }
        let create_partition: CreatePartition = proc!(c"WHvCreatePartition", CreatePartition);
        let set_property: SetProperty = proc!(c"WHvSetPartitionProperty", SetProperty);
        let setup_partition: SetupPartition = proc!(c"WHvSetupPartition", SetupPartition);
        let create_vp: CreateVp = proc!(c"WHvCreateVirtualProcessor", CreateVp);
        let delete_vp: DeleteVp = proc!(c"WHvDeleteVirtualProcessor", DeleteVp);
        let delete_partition: DeletePartition = proc!(c"WHvDeletePartition", DeletePartition);
        let map_gpa: MapGpa = proc!(c"WHvMapGpaRange", MapGpa);
        let unmap_gpa: UnmapGpa = proc!(c"WHvUnmapGpaRange", UnmapGpa);
        let set_registers: SetRegisters =
            proc!(c"WHvSetVirtualProcessorRegisters", SetRegisters);
        let run_vp: RunVp = proc!(c"WHvRunVirtualProcessor", RunVp);
        let cancel_vp: CancelVp = proc!(c"WHvCancelRunVirtualProcessor", CancelVp);
        let request_interrupt: RequestInterrupt =
            proc!(c"WHvRequestInterrupt", RequestInterrupt);

        let mut partition: Handle = std::ptr::null_mut();
        let hr = create_partition(&mut partition);
        if hr != 0 || partition.is_null() {
            FreeLibrary(module);
            return format!("No se pudo crear la partición WHPX (error {hr:#010x}).");
        }
        // WHvPartitionPropertyCodeProcessorCount = 0x1fff; la unión
        // WHV_PARTITION_PROPERTY ocupa 16 bytes.
        let mut property = [0u8; 16];
        property[0..4].copy_from_slice(&2u32.to_ne_bytes());
        // Emulación LAPIC de WHPX (código 4101, modo XApic=1): sin esto
        // las interrupciones inyectadas no llegan al kernel.
        let mut lapic = [0u8; 16];
        lapic[0..4].copy_from_slice(&1u32.to_ne_bytes());
        let _ = set_property(
            partition,
            4101,
            lapic.as_ptr() as *const c_void,
            lapic.len() as u32,
        );
        let hr = set_property(
            partition,
            0x0000_1fff,
            property.as_ptr() as *const c_void,
            16,
        );
        if hr != 0 {
            delete_partition(partition);
            FreeLibrary(module);
            return format!("WHPX rechazó configurar 2 vCPU (error {hr:#010x}).");
        }
        let hr = setup_partition(partition);
        if hr != 0 {
            delete_partition(partition);
            FreeLibrary(module);
            return format!("WHPX rechazó arrancar la partición (error {hr:#010x}).");
        }
        // Memoria invitada real: 256 MB reservados en el PC y mapeados
        // como RAM física del invitado desde la dirección 0.
        // MEM_COMMIT|MEM_RESERVE = 0x3000, PAGE_READWRITE = 0x04.
        // WHvMapGpaRangeFlagRead|Write|Execute = 1|2|4 = 7.
        const GUEST_RAM: usize = 256 * 1024 * 1024;
        let guest_memory = VirtualAlloc(std::ptr::null_mut(), GUEST_RAM, 0x3000, 0x04);
        if guest_memory.is_null() {
            delete_partition(partition);
            FreeLibrary(module);
            return "No se pudieron reservar 256 MB para la memoria invitada.".into();
        }
        let hr = map_gpa(partition, guest_memory, 0, GUEST_RAM as u64, 7);
        if hr != 0 {
            VirtualFree(guest_memory, 0, 0x8000);
            delete_partition(partition);
            FreeLibrary(module);
            return format!("WHPX rechazó mapear la memoria invitada (error {hr:#010x}).");
        }
        // Kernel Linux real (Alpine LTS 6.12, bzImage) incrustado:
        // se carga su parte protegida en 16 MB y se entra por la
        // entrada de 64 bits (+0x200) con RSI apuntando a boot_params,
        // según el protocolo de arranque x86 de Linux.
        const KERNEL: &[u8] = include_bytes!("../kernel/vmlinuz-lts");
        const INITRD: &[u8] = include_bytes!("../kernel/initramfs.cpio.gz");
        const INITRD_ADDR: usize = 0x600_0000;
        const KERNEL_ADDR: usize = 0x100_0000;
        const BOOT_PARAMS: usize = 0x7_0000;
        let setup_sects = if KERNEL[0x1F1] == 0 { 4 } else { KERNEL[0x1F1] } as usize;
        let protected_offset = (setup_sects + 1) * 512;
        std::ptr::copy_nonoverlapping(
            KERNEL.as_ptr().add(protected_offset),
            (guest_memory as *mut u8).add(KERNEL_ADDR),
            KERNEL.len() - protected_offset,
        );
        // boot_params: cabecera setup del bzImage + campos del cargador.
        std::ptr::copy_nonoverlapping(
            KERNEL.as_ptr().add(0x1F1),
            (guest_memory as *mut u8).add(BOOT_PARAMS + 0x1F1),
            0x290 - 0x1F1,
        );
        let guest = guest_memory as *mut u8;
        let write_u8 = |offset: usize, value: u8| std::ptr::write(guest.add(offset), value);
        let write_u16 = |offset: usize, value: u16| {
            std::ptr::write_unaligned(guest.add(offset) as *mut u16, value)
        };
        let write_u32 = |offset: usize, value: u32| {
            std::ptr::write_unaligned(guest.add(offset) as *mut u32, value)
        };
        write_u8(BOOT_PARAMS + 0x210, 0xFF); // type_of_loader
        write_u8(BOOT_PARAMS + 0x211, KERNEL[0x211] | 0x01); // LOADED_HIGH
        write_u16(BOOT_PARAMS + 0x224, 0xDE00); // heap_end_ptr
        write_u32(BOOT_PARAMS + 0x228, 0x2_0000); // cmd_line_ptr
        write_u32(BOOT_PARAMS + 0x214, KERNEL_ADDR as u32); // code32_start
        write_u16(BOOT_PARAMS + 0x1FA, 0xFFFF); // vid_mode normal
        write_u32(BOOT_PARAMS + 0x1E0, 261_120); // alt_mem_k (255 MB)
        std::ptr::copy_nonoverlapping(
            INITRD.as_ptr(),
            (guest_memory as *mut u8).add(INITRD_ADDR),
            INITRD.len(),
        );
        write_u32(BOOT_PARAMS + 0x218, INITRD_ADDR as u32); // ramdisk_image
        write_u32(BOOT_PARAMS + 0x21C, INITRD.len() as u32); // ramdisk_size
        // Mapa e820: RAM baja, hueco reservado y RAM alta hasta 256 MB.
        write_u8(BOOT_PARAMS + 0x1E8, 3);
        let e820 = [
            (0u64, 0x9FC00u64, 1u32),
            (0x9FC00, 0x60400, 2),
            (0x10_0000, 255 * 1024 * 1024, 1),
        ];
        for (index, (addr, size, kind)) in e820.iter().enumerate() {
            let base = BOOT_PARAMS + 0x2D0 + index * 20;
            std::ptr::write_unaligned(guest.add(base) as *mut u64, *addr);
            std::ptr::write_unaligned(guest.add(base + 8) as *mut u64, *size);
            write_u32(base + 16, *kind);
        }
        let cmdline = b"console=ttyS0 earlyprintk=serial,0x3f8,115200 loglevel=7 panic=1 nokaslr lapic acpi=off pci=off lpj=2000000 tsc=reliable clocksource=jiffies no_timer_check rdinit=/init\0";
        std::ptr::copy_nonoverlapping(cmdline.as_ptr(), guest.add(0x2_0000), cmdline.len());
        // Tablas de páginas identidad para los 256 MB: PML4 en
        // 0x10000, PDPT en 0x11000 y PD en 0x12000 con páginas de
        // 2 MB (presente + escribible + página grande = 0x83).
        let write_u64 = |offset: usize, value: u64| {
            std::ptr::write_unaligned(
                (guest_memory as *mut u8).add(offset) as *mut u64,
                value,
            );
        };
        write_u64(0x10000, 0x11003);
        write_u64(0x11000, 0x12003);
        for index in 0..128u64 {
            write_u64(0x12000 + (index as usize) * 8, (index << 21) | 0x83);
        }
        let mut created = 0;
        for index in 0..2u32 {
            if create_vp(partition, index, 0) == 0 {
                created += 1;
            }
        }
        let mut guest_result = String::new();
        if created == 2 {
            // Registros: Cr0, Cr3, Cr4, Efer, Cs, Ds, Ss, Rip,
            // Rflags, Rsp, Rsi. Modo largo: PE+PG, PAE, EFER.LME.
            let names: [u32; 11] = [
                0x1c, 0x1e, 0x1f, 0x2001, 0x13, 0x15, 0x14, 0x10, 0x11, 0x04,
                0x06,
            ];
            let mut values = [[0u8; 16]; 11];
            values[0][0..8].copy_from_slice(&0x8000_0011u64.to_ne_bytes()); // Cr0
            values[1][0..8].copy_from_slice(&0x10000u64.to_ne_bytes()); // Cr3 PML4
            values[2][0..8].copy_from_slice(&0x20u64.to_ne_bytes()); // Cr4 PAE
            values[3][0..8].copy_from_slice(&0x100u64.to_ne_bytes()); // Efer LME
            // Segmento: base u64, límite u32, selector u16, atributos u16.
            let segment = |attributes: u16| {
                let mut value = [0u8; 16];
                value[8..12].copy_from_slice(&0xFFFF_FFFFu32.to_ne_bytes());
                value[14..16].copy_from_slice(&attributes.to_ne_bytes());
                value
            };
            values[4] = segment(0xA09B); // Cs 64 bits ejecutable/legible
            values[5] = segment(0xC093); // Ds legible/escribible
            values[6] = segment(0xC093); // Ss legible/escribible
            values[7][0..8]
                .copy_from_slice(&((KERNEL_ADDR + 0x200) as u64).to_ne_bytes()); // Rip
            values[8][0..8].copy_from_slice(&0x2u64.to_ne_bytes()); // Rflags
            values[9][0..8].copy_from_slice(&0x7C000u64.to_ne_bytes()); // Rsp
            values[10][0..8]
                .copy_from_slice(&(BOOT_PARAMS as u64).to_ne_bytes()); // Rsi
            let hr = set_registers(
                partition,
                0,
                names.as_ptr(),
                names.len() as u32,
                values.as_ptr() as *const u8,
            );
            if hr != 0 {
                guest_result = format!("WHPX rechazó el estado inicial de la vCPU (error {hr:#010x}).");
            } else {
                // Bucle de salidas del kernel: serial 0x3F8 capturado,
                // lecturas de puertos respondidas (LSR listo), resto de
                // salidas avanzando el Rip. Para en HLT, panic o límite.
                let mut serial = String::new();
                let mut last_reason = 0u32;
                let mut run_error = 0i32;
                let mut exits = 0u32;
                let mut port_counts: std::collections::HashMap<u16, u32> =
                    std::collections::HashMap::new();
                let mut pit_reload: u16 = 0xFFFF;
                let mut pit_low: u8 = 0;
                let mut pit_write_high = false;
                let mut pit_read_high = false;
                let mut pit_start = std::time::Instant::now();
                let mut port61: u8 = 0;
                let mut first_rip = 0u64;
                let mut last_rip = 0u64;
                // Vigilante: si el kernel se queda sin salir (esperando
                // un temporizador que aún no emulamos), cancela la vCPU
                // a los 20 segundos para que la app nunca se cuelgue.
                let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                {
                    let done = done.clone();
                    let partition_addr = partition as usize;
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(20));
                        if !done.load(std::sync::atomic::Ordering::SeqCst) {
                            cancel_vp(partition_addr as Handle, 0);
                        }
                    });
                }
                let deadline =
                    std::time::Instant::now() + std::time::Duration::from_secs(15);
                for _ in 0..3_000_000 {
                    if std::time::Instant::now() > deadline {
                        break;
                    }
                    let mut exit_context = [0u8; 512];
                    let hr = run_vp(
                        partition,
                        0,
                        exit_context.as_mut_ptr(),
                        exit_context.len() as u32,
                    );
                    if hr != 0 {
                        run_error = hr;
                        break;
                    }
                    exits += 1;
                    last_reason =
                        u32::from_ne_bytes(exit_context[0..4].try_into().unwrap());
                    if last_reason == 8 {
                        // HLT: inyectamos la interrupción del temporizador
                        // (IRQ0, vector 0x30) para despertar al kernel.
                        for vector in [0x30u32, 0x34] {
                            let mut control = [0u8; 16];
                            control[12..16].copy_from_slice(&vector.to_ne_bytes());
                            let _ =
                                request_interrupt(partition, control.as_ptr(), 16);
                        }
                        std::thread::sleep(std::time::Duration::from_millis(1));
                        continue;
                    }
                    let rip =
                        u64::from_ne_bytes(exit_context[32..40].try_into().unwrap());
                    if first_rip == 0 {
                        first_rip = rip;
                    }
                    last_rip = rip;
                    let mut instruction_length = (exit_context[10] & 0x0F) as u64;
                    if instruction_length == 0 && last_reason == 2 {
                        instruction_length = exit_context[48] as u64;
                    }
                    if instruction_length == 0 {
                        instruction_length = 1;
                    }
                    let mut names = [0x10u32, 0x00];
                    let mut values = [[0u8; 16]; 2];
                    values[0][0..8]
                        .copy_from_slice(&(rip + instruction_length).to_ne_bytes());
                    let mut count = 1u32;
                    if last_reason == 2 {
                        let access =
                            u32::from_ne_bytes(exit_context[68..72].try_into().unwrap());
                        let port =
                            u16::from_ne_bytes(exit_context[72..74].try_into().unwrap());
                        let rax =
                            u64::from_ne_bytes(exit_context[80..88].try_into().unwrap());
                        *port_counts.entry(port).or_insert(0) += 1;
                        if access & 1 == 1 {
                            if port == 0x3F8 && serial.len() < 30_000 {
                                serial.push((rax & 0xFF) as u8 as char);
                            }
                            match port {
                                0x43 => {
                                    pit_write_high = false;
                                    pit_read_high = false;
                                }
                                0x42 => {
                                    if pit_write_high {
                                        pit_reload =
                                            ((rax as u8 as u16) << 8) | pit_low as u16;
                                        pit_start = std::time::Instant::now();
                                        pit_write_high = false;
                                    } else {
                                        pit_low = rax as u8;
                                        pit_write_high = true;
                                    }
                                }
                                0x61 => port61 = rax as u8,
                                _ => {}
                            }
                        } else {
                            let pit_count = {
                                let ticks = (pit_start.elapsed().as_nanos() as u64)
                                    .saturating_mul(1_193_182)
                                    / 1_000_000_000;
                                (pit_reload as u64).wrapping_sub(ticks) as u16
                            };
                            let value: u64 = match port {
                                0x3FD => 0x60, // LSR: transmisor listo
                                0x3F8..=0x3FE => 0,
                                0x42 => {
                                    let byte = if pit_read_high {
                                        (pit_count >> 8) as u8
                                    } else {
                                        pit_count as u8
                                    };
                                    pit_read_high = !pit_read_high;
                                    byte as u64
                                }
                                0x61 => {
                                    let out = if pit_count == 0 { 0x20 } else { 0 };
                                    (port61 & 0x0F) as u64 | out
                                }
                                _ => 0xFF,
                            };
                            values[1][0..8].copy_from_slice(&value.to_ne_bytes());
                            count = 2;
                        }
                    }
                    if set_registers(
                        partition,
                        0,
                        names.as_ptr(),
                        count,
                        values.as_ptr() as *const u8,
                    ) != 0
                    {
                        break;
                    }
                    if serial.contains("TURRON-INIT-OK") || serial.contains("Kernel panic") || serial.len() >= 30_000 {
                        break;
                    }
                }
                done.store(true, std::sync::atomic::Ordering::SeqCst);
                let mut ports: Vec<(u16, u32)> = port_counts.into_iter().collect();
                ports.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
                let ports_text = ports
                    .iter()
                    .take(6)
                    .map(|(port, count)| format!("0x{port:04X}×{count}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let clean: Vec<char> = serial
                    .chars()
                    .filter(|c| *c == '\n' || !c.is_control())
                    .collect();
                let excerpt: String =
                    clean[clean.len().saturating_sub(1400)..].iter().collect();
                if serial.contains("TURRON-INIT-OK") {
                    guest_result = format!(
                        "¡SISTEMA INVITADO VIVO en tu PC! Salidas del motor: {exits}, última {last_reason}. Primeros mensajes del kernel por la consola serial:\n{excerpt}"
                    );
                } else {
                    guest_result = format!(
                        "El kernel aún no habló por la consola (error {run_error:#010x}, salidas {exits}, última {last_reason}, puertos {ports_text}, Rip {first_rip:#x}→{last_rip:#x}). Capturado:\n{excerpt}"
                    );
                }
            }
        }
        for index in 0..created {
            delete_vp(partition, index);
        }
        unmap_gpa(partition, 0, GUEST_RAM as u64);
        VirtualFree(guest_memory, 0, 0x8000);
        delete_partition(partition);
        FreeLibrary(module);
        if created == 2 {
            format!("¡Motor ejecutando! WHPX creó la máquina virtual con 2 vCPU y 256 MB de RAM invitada real en tu PC. {guest_result} Siguiente paso: initramfs y dispositivos virtio hacia Android.")
        } else {
            format!("La partición arrancó, pero solo se crearon {created} de 2 vCPU.")
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn test_engine() -> String {
    "La prueba del motor se ejecuta en Windows 10 o Windows 11.".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_10_22h2_is_supported() {
        assert_eq!(windows_support(19045).0, Status::Ok);
    }

    #[test]
    fn windows_11_is_supported() {
        assert_eq!(windows_support(22631).0, Status::Ok);
    }

    #[test]
    fn four_gb_dual_core_uses_essential_profile_not_block() {
        let info = PcInfo {
            ram_gb: Some(3.8),
            cores: Some(2),
            ..Default::default()
        };
        let profile = recommended_profile(&info);
        assert_eq!(profile.name, "Esencial");
        assert_eq!(profile.guest_ram_mb, 1536);
        assert_eq!(profile.target_fps, 30);
        let ram_check = evaluate(&info)
            .into_iter()
            .find(|check| check.name == "Memoria RAM")
            .unwrap();
        assert_eq!(ram_check.status, Status::Warn);
    }

    #[test]
    fn old_windows_10_is_experimental_or_blocked() {
        assert_eq!(windows_support(19043).0, Status::Warn);
        assert_eq!(windows_support(18363).0, Status::Fail);
    }
}
