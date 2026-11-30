# SigmaOS-input-manager

Input device manager for keyboard, mouse, touchpad configuration.

## Features

- Input device management (keyboard, mouse, touchpad, trackpoint, tablet)
- Device driver configuration
- Device settings management
- Default device assignment
- Device enable/disable
- Device detection

## Usage

```bash
# Add a keyboard
sigmaos-input-manager add "Built-in Keyboard" keyboard

# Add a mouse
sigmaos-input-manager add "USB Mouse" mouse

# List all devices
sigmaos-input-manager list

# Set default keyboard
sigmaos-input-manager set-default-keyboard <device-id>

# Enable device
sigmaos-input-manager enable <device-id>

# Set device setting
sigmaos-input-manager set-setting <device-id> dpi 1600
```

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
- [SigmaOS-power-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-power-manager)
