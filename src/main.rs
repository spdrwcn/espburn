use std::io;
use serialport::available_ports;
use std::process::{Command, Stdio};
use std::thread;
use std::sync::{Arc, Mutex};

fn list_ports() -> io::Result<Vec<String>> {
    let ports = available_ports().map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    let port_names: Vec<String> = ports.into_iter().map(|p| p.port_name).collect();
    Ok(port_names)
}

fn execute_commands(port: &str) -> io::Result<()> {
    let commands = vec![
        vec!["esptool.exe", "--port", port, "erase_flash"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "burn_key", "BLOCK_KEY0", r"C:\Users\PC\Desktop\ESP32C3DEV\my_flash_encryption_key.bin", "XTS_AES_128_KEY"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "--chip", "esp32c3", "burn_key", "BLOCK_KEY1", r"C:\Users\PC\Desktop\ESP32C3DEV\digest.bin", "SECURE_BOOT_DIGEST0"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "burn_efuse", "DIS_DOWNLOAD_ICACHE", "0x1", "DIS_DIRECT_BOOT", "0x1", "DIS_USB_JTAG", "0x1", "DIS_PAD_JTAG", "0x1", "DIS_DOWNLOAD_MANUAL_ENCRYPT", "0x1", "SOFT_DIS_JTAG", "0x1"],
        vec!["espefuse.exe", "-p", port, "--do-not-confirm", "write_protect_efuse", "RD_DIS"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "write_protect_efuse", "DIS_ICACHE"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "--chip", "esp32c3", "burn_efuse", "SECURE_BOOT_KEY_REVOKE1"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "--chip", "esp32c3", "burn_efuse", "SECURE_BOOT_KEY_REVOKE2"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "--chip", "esp32c3", "burn_efuse", "SPI_BOOT_CRYPT_CNT", "7"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "--chip", "esp32c3", "burn_efuse", "SECURE_BOOT_EN"],
        vec!["espefuse.exe", "--port", port, "--do-not-confirm", "burn_efuse", "ENABLE_SECURITY_DOWNLOAD"],
        vec!["esptool.exe", "--port", port, "-b", "921600", "--no-stub", "write_flash", "--force", "0x0", r"C:\Users\PC\Desktop\ESP32C3DEV\en_bin\bootloader.bin"],
        vec!["esptool.exe", "--port", port, "-b", "921600", "--no-stub", "write_flash", "--force", "0x8000", r"C:\Users\PC\Desktop\ESP32C3DEV\en_bin\partition-table.bin"],
        vec!["esptool.exe", "--port", port, "-b", "921600", "--no-stub", "write_flash", "--force", "0x10000", r"C:\Users\PC\Desktop\ESP32C3DEV\en_bin\WebUpdater.bin"],
    ];

    for cmd in commands.iter() {
        let status = Command::new(cmd[0])
            .args(&cmd[1..])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("执行命令失败: {}", e)))?;

        if !status.success() {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                format!("命令在端口 {} 上执行失败", port)
            ));
        }
    }

    Ok(())
}

fn main() {
    
    let ports = match list_ports() {
        Ok(ports) => ports,
        Err(e) => {
            eprintln!("获取端口列表失败: {}", e);
            return;
        }
    };

    if ports.is_empty() {
        println!("无可用端口");
        return;
    }

    println!("发现 {} 个端口:", ports.len());
    for port in &ports {
        println!("  - {}", port);
    }
    println!();
    println!("开始执行命令...");

    let results = Arc::new(Mutex::new(Vec::new()));
    let mut handles = vec![];

    for port in ports {
        let port_clone = port.clone();
        let results_clone = Arc::clone(&results);
        
        let handle = thread::spawn(move || {
            let result = execute_commands(&port_clone);
            let mut results = results_clone.lock().unwrap();
            results.push((port_clone.clone(), result));
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("\n=== 执行结果汇总 ===");
    let results = results.lock().unwrap();
    for (port, result) in results.iter() {
        match result {
            Ok(_) => println!("[{}] ✓ 成功", port),
            Err(e) => println!("[{}] ✗ 失败: {}", port, e),
        }
    }
}