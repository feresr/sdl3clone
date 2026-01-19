use sdl3::gpu::Device;

#[unsafe(no_mangle)]
pub extern "C" fn update_game(device: &Device) {
    let device_clone = device.clone();
    // Do something with device to avoid compiler optimization
    let command_buffer = device_clone.acquire_command_buffer().unwrap();
    command_buffer.submit().unwrap();
}