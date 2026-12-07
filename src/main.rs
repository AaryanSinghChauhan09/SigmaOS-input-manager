use sigmaos_input_manager::{InputDevice, InputDeviceType, InputManager};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add <name> <type> - Add input device");
        eprintln!("  remove <id> - Remove input device");
        eprintln!("  list - List all devices");
        eprintln!("  list-by-type <type> - List devices by type");
        eprintln!("  set-default-keyboard <id> - Set default keyboard");
        eprintln!("  set-default-mouse <id> - Set default mouse");
        eprintln!("  set-default-touchpad <id> - Set default touchpad");
        eprintln!("  enable <id> - Enable device");
        eprintln!("  disable <id> - Disable device");
        eprintln!("  detect - Detect input devices");
        eprintln!("  set-driver <id> <driver> - Set device driver");
        eprintln!("  set-setting <id> <key> <value> - Set device setting");
        process::exit(1);
    }

    let state_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/input.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/input.json"));

    let mut manager = match InputManager::new(state_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize input manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add <name> <type>", args[0]);
                process::exit(1);
            }
            let name = &args[2];
            let device_type = match args[3].as_str() {
                "keyboard" => InputDeviceType::Keyboard,
                "mouse" => InputDeviceType::Mouse,
                "touchpad" => InputDeviceType::Touchpad,
                "trackpoint" => InputDeviceType::Trackpoint,
                "tablet" => InputDeviceType::Tablet,
                _ => {
                    eprintln!(
                        "Invalid device type. Use: keyboard, mouse, touchpad, trackpoint, tablet"
                    );
                    process::exit(1);
                }
            };
            let device = InputDevice::new(name.clone(), device_type);
            manager.add_device(device)?;
            manager.save()?;
            println!("Device added successfully");
            Ok(())
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_device(&args[2])?;
            if removed {
                manager.save()?;
                println!("Device removed successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "list" => {
            let devices = manager.list_devices();
            println!("Input Devices:");
            for device in devices {
                println!(
                    "  {}: {} ({:?}) - {:?}",
                    device.id, device.name, device.device_type, device.status
                );
            }
            Ok(())
        }
        "list-by-type" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-by-type <type>", args[0]);
                process::exit(1);
            }
            let device_type = match args[2].as_str() {
                "keyboard" => InputDeviceType::Keyboard,
                "mouse" => InputDeviceType::Mouse,
                "touchpad" => InputDeviceType::Touchpad,
                "trackpoint" => InputDeviceType::Trackpoint,
                "tablet" => InputDeviceType::Tablet,
                _ => {
                    eprintln!("Invalid device type");
                    process::exit(1);
                }
            };
            let devices = manager.list_devices_by_type(&device_type);
            println!("Devices of type {:?}:", device_type);
            for device in devices {
                println!("  {}: {} ({:?})", device.id, device.name, device.status);
            }
            Ok(())
        }
        "set-default-keyboard" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default-keyboard <id>", args[0]);
                process::exit(1);
            }
            manager.set_default_keyboard(args[2].clone())?;
            manager.save()?;
            println!("Default keyboard set successfully");
            Ok(())
        }
        "set-default-mouse" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default-mouse <id>", args[0]);
                process::exit(1);
            }
            manager.set_default_mouse(args[2].clone())?;
            manager.save()?;
            println!("Default mouse set successfully");
            Ok(())
        }
        "set-default-touchpad" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default-touchpad <id>", args[0]);
                process::exit(1);
            }
            manager.set_default_touchpad(args[2].clone())?;
            manager.save()?;
            println!("Default touchpad set successfully");
            Ok(())
        }
        "enable" => {
            if args.len() < 3 {
                eprintln!("Usage: {} enable <id>", args[0]);
                process::exit(1);
            }
            manager.enable_device(&args[2])?;
            manager.save()?;
            println!("Device enabled successfully");
            Ok(())
        }
        "disable" => {
            if args.len() < 3 {
                eprintln!("Usage: {} disable <id>", args[0]);
                process::exit(1);
            }
            manager.disable_device(&args[2])?;
            manager.save()?;
            println!("Device disabled successfully");
            Ok(())
        }
        "detect" => {
            let devices = manager.detect_devices()?;
            println!("Detected devices:");
            for device in devices {
                println!(
                    "  {}: {} ({:?})",
                    device.id, device.name, device.device_type
                );
            }
            Ok(())
        }
        "set-driver" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-driver <id> <driver>", args[0]);
                process::exit(1);
            }
            if let Some(device) = manager.get_device_mut(&args[2]) {
                device.set_driver(args[3].clone());
                manager.save()?;
                println!("Driver set successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        "set-setting" => {
            if args.len() < 5 {
                eprintln!("Usage: {} set-setting <id> <key> <value>", args[0]);
                process::exit(1);
            }
            if let Some(device) = manager.get_device_mut(&args[2]) {
                device.set_setting(args[3].clone(), args[4].clone());
                manager.save()?;
                println!("Setting updated successfully");
            } else {
                eprintln!("Device not found");
                process::exit(1);
            }
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
