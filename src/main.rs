use sysinfo::System;

fn main() {
    // Note: If your compiler says `System::new_all()` is not a `Result`,
    // simply remove `.expect("Failed to initialize System")` on the line below.
    let mut sys = System::new_all().expect("Failed to initialize System");

    let version = "0.1.1";

    loop {
        print!("\x1B[2J\x1B[H");
        print_banner();

        let (cpu_cores, total_ram, ram_in_use, architecture, operating_system) =
            grab_values(&mut sys);

        print_information(version);

        print_system_specs(
            cpu_cores,
            total_ram,
            ram_in_use,
            architecture,
            operating_system,
        );

        memory_monitor(ram_in_use, total_ram as f32);

        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn print_banner() {
    println!("========================");
    println!("\tSYSPEEK");
    println!("Linux system diagnostics");
    println!("========================");
    println!();
}

fn print_information(version_number: &str) {
    println!("Application: SYSPEEK");
    println!("Version: {version_number}");
    println!("Status: Running");
    println!();
    println!("Welcome to SYSPEEK");
}

fn print_system_specs(
    cpu_cores: u32,
    total_ram: u32,
    ram_in_use: f32,
    architecture: String,
    operating_system: String,
) {
    println!();
    println!("\tSYSTEM INFORMATION");
    println!();
    println!("CPU cores: {cpu_cores}");
    println!("Total RAM: {total_ram} GB");
    println!("Total RAM in use: {ram_in_use:.2} GB");
    println!("Architecture: {architecture}");
    println!("Operating system: {operating_system}");
    println!();

    if total_ram as f32 >= ram_in_use {
        println!("System status: Operational");
    }
}

fn memory_monitor(ram_in_use: f32, ram: f32) {
    println!("===== MEMORY MONITOR =====");
    println!();
    println!("Total RAM:\t{ram:.2} GB");
    println!("Used RAM:\t{ram_in_use:.2} GB");

    let av_ram = ram - ram_in_use;
    println!("Available RAM:\t{av_ram:.2} GB");
    println!();

    let mem_util = if ram > 0.0 {
        (ram_in_use / ram) * 100.0
    } else {
        0.0
    };

    println!("Memory utilisation: {mem_util:.1}%");
    println!();

    if mem_util <= 80.0 {
        println!("Memory status: Normal");
    } else {
        println!("WARNING: High memory utilisation");
        println!("Memory status: High");
    }
}

fn grab_values(sys: &mut System) -> (u32, u32, f32, String, String) {
    // Refresh only memory each second for fast, low-overhead polling
    sys.refresh_memory();

    let total_ram = (sys.total_memory() / 1_073_741_824) as u32;
    let ram_in_use = sys.used_memory() as f32 / 1_073_741_824.0;

    let cpu_cores = System::physical_core_count().unwrap_or(0) as u32;
    let architecture = System::cpu_arch();
    let operating_system = System::name().unwrap_or_else(|_| "Unknown OS".to_string());

    (
        cpu_cores,
        total_ram,
        ram_in_use,
        architecture,
        operating_system,
    )
}
